use crate::{
    action::Block,
    profile::Profile,
    storage::{self, ORIGINAL, PREVIOUS},
    wire::{Mouse, Status},
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub status: Status,
    pub profile: Profile,
}

impl Snapshot {
    pub fn read() -> Result<Self> {
        let m = Mouse::open()?;
        Self::from_mouse(&m)
    }
    fn from_mouse(m: &Mouse) -> Result<Self> {
        let profile = read_profile(m, m.status.model)?;
        let first = storage::path(ORIGINAL)?;
        if !first.try_exists()? {
            storage::put(&first, &profile)?;
        }
        Ok(Self {
            status: m.status.clone(),
            profile,
        })
    }
    pub fn commit(&self, desired: &Profile) -> Result<Self> {
        let m = Mouse::open()?;
        ensure!(
            self.status.product_id == m.status.product_id
                && self.status.model == m.status.model
                && self.status.firmware == m.status.firmware
                && self.status.profile == m.status.profile,
            "Device changed. Refresh first"
        );
        let current = Self::from_mouse(&m)?;
        ensure!(
            self.profile == current.profile,
            "Settings changed on the mouse. Refresh before applying"
        );
        if *desired == self.profile {
            return Ok(current);
        }
        let mut undo = Transaction::prepare(&m, &self.profile, desired)?;
        undo.target = Some(Target::from(&m.status));
        let path = recovery_path()?;
        ensure!(
            !path.try_exists()?,
            "A previous write was interrupted. Use Recover first"
        );
        storage::put(&storage::path(PREVIOUS)?, &self.profile)?;
        storage::put(&path, &undo)?;
        match undo.apply(&m) {
            Ok(()) => {
                std::fs::remove_file(path)?;
                Ok(Self {
                    profile: desired.clone(),
                    status: m.status.clone(),
                })
            }
            Err(err) => {
                if let Err(e) = undo.revert(&m) {
                    bail!(
                        "Write failed ({err:#}). Recovery needed ({e:#}). Reconnect and use Recover"
                    )
                }
                std::fs::remove_file(path)?;
                bail!("Changes rolled back. {err:#}")
            }
        }
    }
}

fn recovery_path() -> Result<PathBuf> {
    Ok(storage::dir()?.join("pending.json"))
}
pub fn interrupted() -> bool {
    recovery_path().is_ok_and(|p| p.exists())
}
pub fn recover() -> Result<Snapshot> {
    let m = Mouse::open()?;
    let path = recovery_path()?;
    let undo: Transaction = storage::get(&path)?;
    ensure!(
        undo.before.model == m.status.model,
        "Different hardware revision"
    );
    if let Some(target) = &undo.target {
        ensure!(
            *target == Target::from(&m.status),
            "Connect the original device, firmware and hardware profile"
        );
    }
    undo.revert(&m)?;
    let result = Snapshot::from_mouse(&m)?;
    std::fs::remove_file(path)?;
    Ok(result)
}

trait Memory {
    fn read(&self, address: usize, len: usize) -> Result<Vec<u8>>;
    fn write(&self, address: usize, data: &[u8]) -> Result<()>;
    fn boost(&self) -> Result<Option<bool>>;
    fn set_boost(&self, on: bool) -> Result<()>;
}

impl Memory for Mouse {
    fn read(&self, address: usize, len: usize) -> Result<Vec<u8>> {
        self.read(address, len)
    }
    fn write(&self, address: usize, data: &[u8]) -> Result<()> {
        self.write(address, data)
    }
    fn boost(&self) -> Result<Option<bool>> {
        self.boost()
    }
    fn set_boost(&self, on: bool) -> Result<()> {
        self.set_boost(on)
    }
}
fn read_profile(m: &impl Memory, model: u8) -> Result<Profile> {
    let header = m.read(0, 187)?;
    Profile::read(&header, model, m.boost()?, |a, len| m.read(a, len))
}

// The receiver exposes no unique serial. Check all stable identity fields
// available on reconnect and never include OS paths or live battery readings.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Target {
    product_id: String,
    firmware: String,
    profile: u8,
}

impl From<&Status> for Target {
    fn from(status: &Status) -> Self {
        Self {
            product_id: status.product_id.clone(),
            firmware: status.firmware.clone(),
            profile: status.profile,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Transaction {
    #[serde(default)]
    target: Option<Target>,
    before: Profile,
    after: Profile,
    saved: Vec<Block>,
}
impl Transaction {
    fn prepare(m: &impl Memory, before: &Profile, after: &Profile) -> Result<Self> {
        let mut saved = vec![];
        for (addr, bytes) in after.changes(before)? {
            let len = match addr {
                768.. => 384,
                256.. => 32,
                _ => bytes.len(),
            };
            let record = m.read(addr, len)?;
            if addr >= 256 {
                restore_bytes(addr, &record)?;
            }
            saved.push((addr, record));
        }
        Ok(Self {
            target: None,
            before: before.clone(),
            after: after.clone(),
            saved,
        })
    }
    fn apply(&self, m: &impl Memory) -> Result<()> {
        for ((addr, bytes), (_, old)) in self.after.changes(&self.before)?.iter().zip(&self.saved) {
            ensure!(
                *old == m.read(*addr, old.len())?,
                "Value changed while preparing write"
            );
            write_verified(m, *addr, &old[..bytes.len()], bytes)?;
        }
        if self.before.boost != self.after.boost {
            m.set_boost(self.after.boost.context("Receiver unavailable")?)?;
        }
        ensure!(
            read_profile(m, self.after.model)? == self.after,
            "Final verification did not match requested settings"
        );
        Ok(())
    }
    fn revert(&self, m: &impl Memory) -> Result<()> {
        // Reconstruct allowed destinations from validated profile changes.
        self.before.validate()?;
        let plan = self.after.changes(&self.before)?;
        ensure!(plan.len() == self.saved.len(), "Recovery data incomplete");
        let current = m.boost()?;
        ensure!(
            current == self.before.boost || current == self.after.boost,
            "Connect using the original transport"
        );
        let mut present = vec![];
        let mut header = m.read(0, 187)?;
        for ((a, old), (addr, new)) in self.saved.iter().zip(&plan) {
            let len = match *addr {
                768.. => 384,
                256.. => 32,
                _ => new.len(),
            };
            ensure!(a == addr && old.len() == len, "Damaged recovery record");
            if *a < 256 {
                header
                    .get_mut(*a..*a + len)
                    .context("Invalid recovery range")?
                    .copy_from_slice(old);
            }
            let now = m.read(*a, old.len())?;
            let prior = restore_bytes(*a, old)?;
            for (i, &value) in now.iter().enumerate() {
                ensure!(
                    value == old[i] || Some(&value) == new.get(i) || Some(&value) == prior.get(i),
                    "Conflicting settings at {a}. Recovery stopped"
                );
            }
            present.push(now);
        }
        // Reconstruct the profile in memory first. A corrupt backup must
        // fail before even the first restore packet is sent to the mouse.
        let restored =
            Profile::read(
                &header,
                self.before.model,
                self.before.boost,
                |a, n| match self.saved.iter().find(|(start, _)| *start == a) {
                    Some((_, bytes)) => Ok(bytes.clone()),
                    None => m.read(a, n),
                },
            )?;
        ensure!(
            restored == self.before,
            "Recovery data does not match the original profile"
        );
        if current != self.before.boost {
            m.set_boost(self.before.boost.context("Missing receiver")?)?;
        }
        for ((a, old), now) in self.saved.iter().zip(present).rev() {
            if now != *old {
                let prior = restore_bytes(*a, old)?;
                write_verified(m, *a, &now[..prior.len()], &prior)?;
            }
        }
        ensure!(
            read_profile(m, self.before.model)? == self.before,
            "Restored profile differs from the backup"
        );
        Ok(())
    }
}

// The receiver commits a variable-length slot only after the complete
// checksummed record arrives. Unused FF-filled slots need a real empty record.
fn restore_bytes(addr: usize, raw: &[u8]) -> Result<Vec<u8>> {
    if addr < 256 {
        return Ok(raw.to_vec());
    }
    let (offset, stride, limit) = if addr >= 768 { (31, 5, 70) } else { (0, 3, 10) };
    let count = *raw.get(offset).context("Missing slot length")? as usize;
    if raw.iter().all(|x| *x == 255) {
        let mut empty = vec![255; offset + 2];
        empty[0] = 0;
        empty[offset] = 0;
        empty[offset + 1] = 85;
        return Ok(empty);
    }
    let len = offset + 2 + count * stride;
    ensure!(
        count <= limit && len <= raw.len() && crate::wire::check(&raw[offset..len]) == 0,
        "Cannot safely restore slot {addr}"
    );
    Ok(raw[..len].to_vec())
}

fn write_verified(m: &impl Memory, addr: usize, old: &[u8], new: &[u8]) -> Result<()> {
    if old == new {
        return Ok(());
    }
    let mut failed = None;
    for (index, b) in new.chunks(10).enumerate() {
        let at = addr + 10 * index;
        if let Err(err) = m.write(at, b) {
            failed = Some(err);
            break;
        }
    }
    if let Some(err) = failed
        && m.read(addr, new.len())? != new
    {
        return Err(err);
    }
    for delay in [0, 20, 100, 300] {
        if delay > 0 {
            std::thread::sleep(std::time::Duration::from_millis(delay));
        }
        if m.read(addr, new.len())? == new {
            return Ok(());
        }
    }

    bail!("Verification failed at offset {addr}")
}

#[cfg(test)]
mod tests;

#[derive(Serialize, Clone, Debug)]
pub struct Quick {
    #[serde(flatten)]
    pub status: Status,
    pub rate: u16,
    pub active: u8,
    pub count: u8,
    pub dpi: u16,
}
impl std::fmt::Display for Quick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Pulsar 3 Pro · {} · {}%{} · {} DPI ({}/{}) · {} Hz",
            self.status.connection,
            self.status.battery,
            if self.status.charging {
                " charging"
            } else {
                ""
            },
            self.dpi,
            self.active,
            self.count,
            self.rate
        )
    }
}
pub fn quick() -> Result<Quick> {
    let m = Mouse::open()?;
    let header = m.read(0, 6)?;
    ensure!(
        header.chunks_exact(2).all(|d| crate::wire::check(d) == 0)
            && [1, 2, 4, 8].contains(&header[0])
            && header[4] < header[2]
            && header[2] as usize <= crate::profile::capacity(m.status.model),
        "Invalid mouse header"
    );
    let data = m.read(12 + header[4] as usize * 4, 4)?;
    ensure!(
        crate::wire::check(&data) == 0 && data[0] == data[1] && data[2] == 0,
        "Invalid DPI record"
    );
    Ok(Quick {
        status: m.status,
        rate: 1000 / header[0] as u16,
        active: header[4] + 1,
        count: header[2],
        dpi: (data[0] as u16 + 1) * 50,
    })
}
