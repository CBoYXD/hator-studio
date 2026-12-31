//! HATOR HTM640, vendor usage FF02:02. No bootloader, reset or pairing commands.
use anyhow::{Context, Result, bail, ensure};
use hidapi::{HidApi, HidDevice};
use serde::Serialize;
use std::{
    fs::File,
    time::{Duration, Instant},
};

const RADIO: u16 = 0x3904;
const USB: u16 = 0x3903;
type Packet = [u8; 17];

pub fn check(data: &[u8]) -> u8 {
    data.iter().fold(0x55u8, |sum, b| sum.wrapping_sub(*b))
}

fn packet(op: u8, address: u16, len: u8, data: &[u8]) -> Packet {
    let mut p = [0; 17];
    p[0] = 8;
    p[1] = op;
    p[3..5].copy_from_slice(&address.to_be_bytes());
    p[5] = len;
    p[6..6 + data.len()].copy_from_slice(data);
    p[16] = check(&p[..16]);
    p
}

fn matches_reply(q: &Packet, r: &Packet) -> bool {
    r[0..2] == q[0..2]
        && check(r) == 0
        && (r[2] != 0
            || match q[1] {
                8 => q[3..6] == r[3..6],
                7 => q == r,
                _ => true,
            })
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Status {
    pub connection: String,
    pub path: String,
    pub product_id: String,
    pub model: u8,
    pub firmware: String,
    pub battery: u8,
    pub charging: bool,
    pub millivolts: u16,
    pub profile: u8,
}

pub struct Mouse {
    dev: HidDevice,
    pub status: Status,
    _lock: File,
}

impl Mouse {
    pub fn open() -> Result<Self> {
        let lock = crate::storage::lock()?;
        let api = HidApi::new()?;
        let wanted = if std::env::var("HATOR_TRANSPORT").as_deref() == Ok("usb") {
            USB
        } else {
            RADIO
        };
        let candidates: Vec<_> = api
            .device_list()
            .filter(|d| {
                d.vendor_id() == 0x379a
                    && d.product_id() == wanted
                    && d.usage_page() == 0xff02
                    && d.usage() == 2
            })
            .collect();
        let info = candidates.first().context(if wanted == USB {
            "Connect the USB cable"
        } else {
            "Connect the Pulsar 3 Pro 2.4 GHz receiver"
        })?;
        let pid = info.product_id();
        ensure!(candidates.len() == 1, "Connect only one Pulsar 3 Pro");
        #[cfg(not(windows))]
        let path = info.path().to_string_lossy().to_string();
        #[cfg(windows)]
        let path = "FF02:02 · Report 8".to_owned();
        let dev = info.open_device(&api).context(if cfg!(windows) {
            "Cannot open the receiver. Close other mouse configuration utilities"
        } else {
            "Cannot open the receiver. Check the HTM640 udev rule"
        })?;
        // Linux exposes the original descriptor. Windows presents each HID
        // collection separately and reconstructs its descriptor from HID caps.
        let mut desc = [0; 4096];
        let n = dev.get_report_descriptor(&mut desc)?;
        #[cfg(target_os = "linux")]
        ensure!(
            desc[..n]
                .windows(9)
                .any(|w| w == [6, 2, 255, 9, 2, 161, 1, 133, 8]),
            "Unexpected mouse HID interface"
        );
        #[cfg(windows)]
        ensure!(
            desc[..n].windows(2).any(|w| w == [0x85, 8]),
            "The selected HID collection does not expose report 8"
        );
        let mut mouse = Self {
            dev,
            _lock: lock,
            status: Status {
                connection: if pid == USB { "USB" } else { "2.4 GHz" }.into(),
                path,
                product_id: format!("379a:{pid:04x}"),
                model: 0,
                firmware: String::new(),
                battery: 0,
                charging: false,
                millivolts: 0,
                profile: 0,
            },
        };
        if pid == RADIO {
            ensure!(
                mouse.query(3)?[6] == 1,
                "Mouse asleep or switched off. Move it to reconnect"
            )
        }
        let mut nonce = [0; 8];
        getrandom::fill(&mut nonce[..4])?;
        let id = mouse.exchange(packet(1, 0, 8, &nonce))?;
        ensure!(
            id[10] == 40 && matches!(id[11], 4 | 14),
            "Unexpected model {}/{}. No changes made",
            id[10],
            id[11]
        );
        mouse.status.model = id[11];
        let b = mouse.query(4)?;
        ensure!(b[6] <= 100, "Invalid battery reading");
        mouse.status.battery = b[6];
        mouse.status.charging = b[7] == 1;
        mouse.status.millivolts = u16::from_be_bytes([b[8], b[9]]);
        let v = mouse.query(18)?;
        mouse.status.firmware = format!("{}.{:02X}", v[6], v[7]);
        mouse.status.profile = mouse.query(14)?[6];
        Ok(mouse)
    }

    fn query(&self, op: u8) -> Result<Packet> {
        self.exchange(packet(op, 0, 0, &[]))
    }

    fn exchange(&self, q: Packet) -> Result<Packet> {
        let op = q[1];
        let tries = if matches!(op, 7 | 22) { 1 } else { 3 };
        for _ in 0..tries {
            ensure!(self.dev.write(&q)? == q.len(), "Short HID write");
            let start = Instant::now();
            while let Some(rem) = Duration::from_millis(350).checked_sub(start.elapsed()) {
                let mut r = [0; 17];
                let n = self
                    .dev
                    .read_timeout(&mut r, rem.as_millis().max(1) as i32)?;
                if n == 0 {
                    break;
                }
                if n != r.len() || !matches_reply(&q, &r) {
                    continue;
                }
                if std::env::var_os("HATOR_TRACE").is_some() && op != 1 {
                    eprintln!("{q:02x?} -> {r:02x?}")
                }
                ensure!(
                    r[2] == 0,
                    "Mouse rejected command {op:02x} (status {})",
                    r[2]
                );
                return Ok(r);
            }
        }
        bail!("No valid response to command {op:02x}. Wake the mouse and retry")
    }

    pub fn read(&self, addr: usize, len: usize) -> Result<Vec<u8>> {
        let mut data = vec![0; len];
        for (index, chunk) in data.chunks_mut(10).enumerate() {
            let offset = (addr + index * 10) as u16;
            let resp = self.exchange(packet(8, offset, chunk.len() as u8, &[]))?;
            chunk.copy_from_slice(&resp[6..6 + chunk.len()]);
        }
        Ok(data)
    }

    pub fn boost(&self) -> Result<Option<bool>> {
        if self.status.product_id == "379a:3903" {
            return Ok(None);
        }
        let r = self.query(23)?;
        ensure!(r[6] <= 1, "Invalid radio setting");
        Ok(Some(r[6] == 1))
    }
    pub(crate) fn set_boost(&self, active: bool) -> Result<()> {
        let mut bytes = [0; 10];
        bytes[0] = active as u8;
        self.exchange(packet(22, 0, 10, &bytes))?;
        ensure!(
            self.boost()? == Some(active),
            "Wireless boost verification failed"
        );
        Ok(())
    }
    pub(crate) fn write(&self, addr: usize, data: &[u8]) -> Result<()> {
        ensure!(!data.is_empty() && data.len() <= 10, "Incorrect write size");
        self.exchange(packet(7, addr.try_into()?, data.len() as u8, data))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captured_read() {
        let req = packet(8, 0, 10, &[]);
        assert_eq!(req[16], 0x3b);
        let mut reply = [
            8, 8, 0, 0, 0, 10, 1, 0x54, 6, 0x4f, 5, 0x50, 0, 0x55, 0, 0x55, 0x92,
        ];
        assert!(matches_reply(&req, &reply));
        assert!(!matches_reply(&packet(8, 1, 10, &[]), &reply));
        reply[6] ^= 1;
        assert!(!matches_reply(&req, &reply));
    }
}
