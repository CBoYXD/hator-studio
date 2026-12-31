//! Demo sessions never start a HID worker or open the live profile directory.
use super::*;
use crate::{portable, wire::Status};
use std::collections::BTreeMap;

pub(super) struct Demo {
    pub profiles: BTreeMap<String, Profile>,
}

impl Demo {
    pub fn new() -> Result<Self> {
        let everyday = portable::sample()?;
        let mut work = everyday.clone();
        work.active = 2;
        work.rate = 500;
        work.light_on = false;
        work.buttons[3] = Binding::Shortcut(vec!["Ctrl".into(), "C".into()]);
        work.buttons[4] = Binding::Shortcut(vec!["Ctrl".into(), "V".into()]);
        let mut game = everyday.clone();
        game.peak_on = true;
        game.sensor_hp = true;
        game.debounce_ms = 2;
        game.buttons[3] = Binding::DpiLock(400);
        Ok(Self {
            profiles: BTreeMap::from([
                ("Everyday".into(), everyday),
                ("Focus".into(), work),
                ("Gaming".into(), game),
            ]),
        })
    }
    pub fn snapshot() -> Result<Snapshot> {
        let profile = portable::sample()?;
        Ok(Snapshot {
            status: Status {
                connection: "2.4 GHz".into(),
                path: "Sample device".into(),
                product_id: "379a:3904".into(),
                model: profile.model,
                firmware: "3.12".into(),
                battery: 84,
                charging: false,
                millivolts: 4070,
                profile: 1,
            },
            profile,
        })
    }
}

impl HatorStudio {
    pub(super) fn demo_action(&mut self, op: Op) -> Result<()> {
        match op {
            Op::Read => {
                let snapshot = Demo::snapshot()?;
                self.draft = Some(snapshot.profile.clone());
                self.baseline = Some(snapshot);
                self.online = true;
                self.message("Demo · Changes stay in this session");
            }
            Op::Apply => {
                let draft = self.draft.as_ref().context("No draft")?;
                let snapshot = self.baseline.as_mut().context("Missing sample")?;
                draft.changes(&snapshot.profile)?;
                snapshot.profile = draft.clone();
                self.message("Saved in this demo session");
            }
            _ => anyhow::bail!("This action needs a real receiver"),
        }
        Ok(())
    }

    pub(super) fn read_profile(&self, name: &str) -> Result<Profile> {
        if let Some(demo) = &self.demo {
            demo.profiles
                .get(name)
                .cloned()
                .context("Missing demo profile")
        } else {
            storage::load(name)
        }
    }

    pub(super) fn store_profile(&mut self, name: &str, p: &Profile) -> Result<()> {
        if let Some(demo) = &mut self.demo {
            storage::user_name(name)?;
            portable::validate(p)?;
            demo.profiles.insert(name.into(), p.clone());
            self.profiles = demo.profiles.keys().cloned().collect();
        } else {
            storage::save(name, p)?;
            self.profiles = storage::names()?;
        }
        Ok(())
    }

    pub(super) fn remove_profile(&mut self, name: &str) -> Result<()> {
        if let Some(demo) = &mut self.demo {
            demo.profiles.remove(name);
            Ok(())
        } else {
            storage::remove(name)
        }
    }
}
