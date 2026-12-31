use crate::{
    action::{self, Binding, Block},
    wire::check,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

pub const BRIGHTNESS: [u8; 10] = [16, 30, 60, 90, 128, 150, 180, 210, 230, 255];
pub const LIGHTS: [&str; 6] = [
    "Off",
    "Rainbow wave",
    "Breathing",
    "Static",
    "Spectrum",
    "Color flares",
];
pub const SLEEP: [(u8, &str); 5] = [
    (3, "30 sec"),
    (6, "1 min"),
    (30, "5 min"),
    (60, "10 min"),
    (255, "Never"),
];
pub const PEAK: [(u8, &str); 6] = [
    (2, "30 sec"),
    (3, "1 min"),
    (4, "2 min"),
    (5, "5 min"),
    (6, "10 min"),
    (7, "15 min"),
];
pub const RATES: [u16; 4] = [125, 250, 500, 1000];
pub type Rgb = [u8; 3];
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub dpi: u16,
    pub color: Rgb,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub model: u8,
    pub rate: u16,
    pub count: u8,
    pub active: u8,
    pub stages: Vec<Stage>,
    pub wheel_on: bool,
    pub wheel_mode: u8,
    pub wheel_brightness: u8,
    pub wheel_speed: u8,
    pub light_on: bool,
    pub light_mode: u8,
    pub light_color: Rgb,
    pub light_brightness: u8,
    pub light_speed: u8,
    pub motion_dark: bool,
    pub debounce_ms: u8,
    pub sleep: u8,
    pub lod: u8,
    pub motion_sync: bool,
    pub angle_snap: bool,
    pub ripple: bool,
    pub peak_on: bool,
    pub peak_time: u8,
    pub sensor_hp: bool,
    pub boost: Option<bool>,
    pub buttons: [Binding; 6],
}

pub fn capacity(model: u8) -> usize {
    if model == 4 { 6 } else { 8 }
}
fn one(n: u8) -> Vec<u8> {
    vec![n, check(&[n])]
}
fn checked(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out.push(check(bytes));
    out
}
pub fn nearest(dpi: u16) -> u16 {
    let n = dpi.clamp(50, 12000);
    let step = if n <= 10000 { 50 } else { 100 };
    (n + step / 2) / step * step
}
impl Profile {
    pub fn current(&self) -> Stage {
        self.stages[self.active as usize - 1]
    }
    pub fn read(
        header: &[u8],
        model: u8,
        boost: Option<bool>,
        extra: impl Fn(usize, usize) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        ensure!(header.len() >= 187, "Incomplete profile");
        for a in [
            0, 2, 4, 10, 76, 78, 80, 82, 167, 169, 171, 173, 175, 177, 179, 181, 183, 185,
        ] {
            ensure!(
                check(&header[a..a + 2]) == 0,
                "Invalid checksum at {a}. Refresh the device"
            );
        }
        ensure!(check(&header[160..167]) == 0, "Invalid lighting checksum");
        for index in [82, 167, 171, 175, 177, 179, 181, 185] {
            ensure!(header[index] <= 1, "Unknown switch value at {index}");
        }
        let count = header[2];
        let active = header[4];
        ensure!(
            header[0] != 0 && active < count && count as usize <= capacity(model),
            "Invalid DPI or polling data"
        );
        let mut stages = vec![];
        for i in 0..capacity(model) {
            let a = 12 + i * 4;
            let d = &header[a..a + 4];
            let c = &header[a + 32..a + 36];
            ensure!(
                check(d) == 0 && check(c) == 0 && d[0] == d[1] && d[2] == 0,
                "Unsupported DPI data at stage {}",
                i + 1
            );
            stages.push(Stage {
                dpi: (d[0] as u16 + 1) * 50,
                color: [c[0], c[1], c[2]],
            });
        }
        let mut buttons = std::array::from_fn(action::default_binding);
        for (i, b) in buttons.iter_mut().enumerate() {
            let a = 96 + 4 * i;
            let raw = [header[a], header[a + 1], header[a + 2]];
            ensure!(check(&header[a..a + 4]) == 0, "Invalid button checksum");
            let data = match action::extra_slot(raw[0], i) {
                Some((start, size)) => extra(start, size)?,
                None => vec![],
            };
            *b = Binding::decode(i, raw, &data).unwrap_or(Binding::Unknown(raw));
        }
        let p = Self {
            model,
            rate: 1000 / header[0] as u16,
            count,
            active: active + 1,
            stages,
            wheel_mode: header[76],
            wheel_brightness: header[78],
            wheel_speed: header[80],
            wheel_on: header[82] == 1,
            light_mode: header[160],
            light_color: [header[161], header[162], header[163]],
            light_speed: header[164],
            light_brightness: header[165],
            light_on: header[167] == 1,
            debounce_ms: header[169],
            motion_sync: header[171] == 1,
            sleep: header[173],
            angle_snap: header[175] == 1,
            ripple: header[177] == 1,
            motion_dark: header[179] == 1,
            peak_on: header[181] == 1,
            peak_time: header[183],
            sensor_hp: header[185] == 1,
            lod: header[10],
            boost,
            buttons,
        };
        p.validate()?;
        Ok(p)
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            matches!(self.model, 4 | 14) && self.stages.len() == capacity(self.model),
            "Wrong HTM640 revision or stage capacity"
        );
        ensure!(
            self.active >= 1
                && self.active <= self.count
                && self.count as usize <= self.stages.len(),
            "Invalid active DPI stage"
        );
        ensure!(
            RATES.contains(&self.rate),
            "Select 125, 250, 500 or 1000 Hz"
        );
        for s in &self.stages {
            ensure!(
                nearest(s.dpi) == s.dpi,
                "DPI must be 50–12000 in steps of 50, or 100 above 10000"
            );
        }
        ensure!(
            self.debounce_ms <= 20 && (1..=if self.model == 4 { 3 } else { 2 }).contains(&self.lod),
            "Invalid sensor settings"
        );
        ensure!(
            SLEEP.iter().any(|x| x.0 == self.sleep) && PEAK.iter().any(|x| x.0 == self.peak_time),
            "Unsupported sleep or peak timer"
        );
        ensure!(
            (1..=2).contains(&self.wheel_mode)
                && self.wheel_speed <= if self.model == 4 { 4 } else { 9 }
                && BRIGHTNESS.contains(&self.wheel_brightness),
            "Invalid DPI lighting settings"
        );
        ensure!(
            (1..=5).contains(&self.light_mode)
                && self.light_speed <= 9
                && self.light_brightness <= 9,
            "Invalid tail lighting settings"
        );
        for (i, button) in self.buttons.iter().enumerate() {
            if !matches!(button, Binding::Unknown(_)) {
                button
                    .encode(i)
                    .with_context(|| format!("Button {}", i + 1))?;
            }
        }
        Ok(())
    }
    /// Only emit changed records. Never rewrite unrecognized or reserved bytes.
    pub fn changes(&self, old: &Self) -> Result<Vec<Block>> {
        self.validate()?;
        ensure!(
            self.model == old.model && self.boost.is_some() == old.boost.is_some(),
            "Different mouse revision or connection"
        );
        let mut out = vec![];
        for (i, (s, before)) in self.stages.iter().zip(&old.stages).enumerate() {
            if s.dpi != before.dpi {
                let raw = (s.dpi / 50 - 1) as u8;
                out.push((12 + 4 * i, checked(&[raw, raw, 0])));
            }
            if s.color != before.color {
                out.push((44 + 4 * i, checked(&s.color)))
            }
        }
        // Move the selector before shrinking the available range.
        if self.count > old.count {
            out.push((2, one(self.count)))
        }
        if self.active != old.active {
            out.push((4, one(self.active - 1)))
        }
        if self.count < old.count {
            out.push((2, one(self.count)))
        }
        if self.rate != old.rate {
            out.push((0, one((1000 / self.rate) as u8)))
        }
        let light = |p: &Profile| {
            let [r, g, b] = p.light_color;
            checked(&[p.light_mode, r, g, b, p.light_speed, p.light_brightness])
        };
        if light(self) != light(old) {
            out.push((160, light(self)))
        }
        macro_rules! field {
            ($addr:expr,$x:ident) => {
                if self.$x != old.$x {
                    out.push(($addr, one(self.$x as u8)))
                }
            };
        }
        field!(10, lod);
        field!(76, wheel_mode);
        field!(78, wheel_brightness);
        field!(80, wheel_speed);
        field!(82, wheel_on);
        field!(167, light_on);
        field!(169, debounce_ms);
        field!(171, motion_sync);
        field!(173, sleep);
        field!(175, angle_snap);
        field!(177, ripple);
        field!(179, motion_dark);
        field!(183, peak_time);
        field!(181, peak_on);
        field!(185, sensor_hp);
        if self.buttons != old.buttons {
            let left = action::default_binding(0);
            ensure!(
                self.buttons.contains(&left),
                "Keep at least one left click assignment"
            );
            for first in [true, false] {
                for (i, b) in self.buttons.iter().enumerate() {
                    if *b != old.buttons[i] && (*b == left) == first {
                        out.extend(b.encode(i)?);
                    }
                }
            }
        }
        Ok(out)
    }
}
