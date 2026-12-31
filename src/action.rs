//! Six physical buttons in firmware order. Key codes are USB HID usages.
use crate::wire::check;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

pub const BUTTONS: [&str; 6] = [
    "Left click",
    "Right click",
    "Wheel click",
    "Back",
    "Forward",
    "DPI button",
];
pub const DEFAULTS: [&str; 6] = [
    "Left click",
    "Right click",
    "Middle click",
    "Back",
    "Forward",
    "Cycle DPI",
];
pub const ACTIONS: &[(&str, [u8; 3])] = &[
    ("Left click", [1, 1, 0]),
    ("Right click", [1, 2, 0]),
    ("Middle click", [1, 4, 0]),
    ("Back", [1, 8, 0]),
    ("Forward", [1, 16, 0]),
    ("Scroll up", [11, 1, 0]),
    ("Scroll down", [11, 2, 0]),
    ("Scroll left", [3, 1, 0]),
    ("Scroll right", [3, 2, 0]),
    ("Cycle DPI", [2, 1, 0]),
    ("Cycle polling rate", [7, 0, 0]),
    ("Switch lighting", [8, 0, 0]),
    ("Switch DPI light", [8, 1, 0]),
    ("Disabled", [0, 0, 0]),
];
pub const MEDIA: &[(&str, u16)] = &[
    ("Play / pause", 205),
    ("Next track", 181),
    ("Previous track", 182),
    ("Stop", 183),
    ("Mute", 226),
    ("Volume up", 233),
    ("Volume down", 234),
    ("Media player", 387),
    ("Mail", 394),
    ("Calculator", 402),
    ("File manager", 404),
    ("Browser home", 547),
    ("Search", 545),
    ("Stop loading", 550),
    ("Refresh", 551),
    ("Bookmarks", 554),
];
pub const MODS: [&str; 8] = [
    "Ctrl", "Shift", "Alt", "Super", "RCtrl", "RShift", "RAlt", "RSuper",
];
const KEYS: &[&str] = &[
    "A",
    "B",
    "C",
    "D",
    "E",
    "F",
    "G",
    "H",
    "I",
    "J",
    "K",
    "L",
    "M",
    "N",
    "O",
    "P",
    "Q",
    "R",
    "S",
    "T",
    "U",
    "V",
    "W",
    "X",
    "Y",
    "Z",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "0",
    "Enter",
    "Esc",
    "Backspace",
    "Tab",
    "Space",
    "-",
    "=",
    "[",
    "]",
    "\\",
    "#",
    ";",
    "'",
    "`",
    ",",
    ".",
    "/",
    "CapsLock",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "PrintScreen",
    "ScrollLock",
    "Pause",
    "Insert",
    "Home",
    "PageUp",
    "Delete",
    "End",
    "PageDown",
    "Right",
    "Left",
    "Down",
    "Up",
    "NumLock",
    "Num/",
    "Num*",
    "Num-",
    "Num+",
    "NumEnter",
    "Num1",
    "Num2",
    "Num3",
    "Num4",
    "Num5",
    "Num6",
    "Num7",
    "Num8",
    "Num9",
    "Num0",
    "Num.",
];
const MOUSE_KEYS: [&str; 5] = ["Mouse1", "Mouse2", "Mouse3", "Mouse4", "Mouse5"];
pub fn keys(mouse: bool) -> impl Iterator<Item = &'static str> {
    KEYS.iter()
        .chain(MODS.iter())
        .chain(MOUSE_KEYS.iter().take(if mouse { 5 } else { 0 }))
        .copied()
}
pub fn parse_key(s: &str) -> Result<String> {
    keys(true)
        .find(|name| name.eq_ignore_ascii_case(s))
        .map(str::to_owned)
        .with_context(|| format!("Unknown key {s}"))
}
fn key_code(key: &str, mouse: bool) -> Result<(u8, u16)> {
    if let Some(i) = MODS.iter().position(|k| *k == key) {
        return Ok((0, 1 << i));
    }
    if let Some(i) = KEYS.iter().position(|k| *k == key) {
        return Ok((1, i as u16 + 4));
    }
    if mouse && let Some(i) = MOUSE_KEYS.iter().position(|k| *k == key) {
        return Ok((4, 1 << i));
    }
    bail!("Invalid key {key}")
}
fn key_name(kind: u8, value: u16) -> Result<String> {
    keys(true)
        .find(|k| key_code(k, true).ok() == Some((kind, value)))
        .map(str::to_owned)
        .context("Unsupported key")
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
// The original key event representation stays compatible with saved profiles.
#[serde(untagged, deny_unknown_fields)]
pub enum Event {
    Key {
        key: String,
        down: bool,
        delay_ms: u16,
    },
    Move {
        dx: i8,
        dy: i8,
        delay_ms: u16,
    },
}
impl Event {
    pub fn delay(&self) -> u16 {
        match self {
            Self::Key { delay_ms, .. } | Self::Move { delay_ms, .. } => *delay_ms,
        }
    }
    pub fn delay_mut(&mut self) -> &mut u16 {
        match self {
            Self::Key { delay_ms, .. } | Self::Move { delay_ms, .. } => delay_ms,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sequence {
    pub name: String,
    pub repeat: u8,
    pub events: Vec<Event>,
}
impl Sequence {
    pub fn new() -> Self {
        Self {
            name: "Macro 1".into(),
            repeat: 1,
            events: vec![],
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.name.trim().is_empty()
                && self.name.len() <= 30
                && !self.name.chars().any(char::is_control),
            "Macro name must be 1 to 30 UTF-8 bytes"
        );
        ensure!(self.repeat > 0, "Enter a repeat count");
        ensure!(
            (1..=70).contains(&self.events.len()),
            "Use 1 to 70 macro events"
        );
        let mut held = std::collections::BTreeSet::new();
        for e in &self.events {
            if let Event::Key { key, down, .. } = e {
                key_code(key, true)?;
                if *down {
                    ensure!(held.insert(key), "Duplicate press of {key}")
                } else {
                    ensure!(held.remove(key), "Release without press for {key}")
                }
            }
        }
        ensure!(held.is_empty(), "Release all held keys before saving");
        Ok(())
    }
    pub fn duration_ms(&self) -> u64 {
        self.events
            .iter()
            .map(|e| u64::from(e.delay()))
            .sum::<u64>()
            * u64::from(self.repeat)
    }
    pub fn tap(&mut self, key: &str, ms: u16) {
        for down in [true, false] {
            self.events.push(Event::Key {
                key: key.into(),
                down,
                delay_ms: ms,
            })
        }
    }
    fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut bytes = vec![255; 32];
        bytes[0] = self.name.len() as u8;
        bytes[1..=self.name.len()].copy_from_slice(self.name.as_bytes());
        bytes[31] = self.events.len() as u8;
        for event in &self.events {
            match event {
                Event::Key { key, down, .. } => {
                    let (kind, code) = key_code(key, true)?;
                    bytes.push(kind | if *down { 128 } else { 64 });
                    bytes.extend(code.to_le_bytes());
                }
                Event::Move { dx, dy, .. } => bytes.extend([0x85, *dx as u8, *dy as u8]),
            }
            bytes.extend(event.delay().to_be_bytes());
        }
        bytes.push(check(&bytes[31..]));
        Ok(bytes)
    }
    fn decode(data: &[u8], repeat: u8) -> Result<Self> {
        ensure!(
            data.len() >= 33 && data[0] <= 30 && data[31] <= 70,
            "Invalid macro header"
        );
        let len = 33 + data[31] as usize * 5;
        ensure!(
            data.len() >= len && check(&data[31..len]) == 0,
            "Invalid macro checksum"
        );
        let mut seq = Self {
            name: String::from_utf8(data[1..1 + data[0] as usize].to_vec())?,
            repeat,
            events: vec![],
        };
        for e in data[32..len - 1].chunks_exact(5) {
            ensure!(matches!(e[0] >> 6, 1 | 2), "Unsupported macro event");
            let delay_ms = u16::from_be_bytes([e[3], e[4]]);
            seq.events.push(if e[0] == 0x85 {
                Event::Move {
                    dx: e[1] as i8,
                    dy: e[2] as i8,
                    delay_ms,
                }
            } else {
                Event::Key {
                    key: key_name(e[0] & 63, u16::from_le_bytes([e[1], e[2]]))?,
                    down: e[0] >> 6 == 2,
                    delay_ms,
                }
            });
        }
        seq.validate()?;
        Ok(seq)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Binding {
    Action(String),
    DpiLock(u16),
    Shortcut(Vec<String>),
    Media(String),
    Macro(Sequence),
    Burst(u8),
    // Unsupported firmware records can be left in place but never synthesized.
    Unknown([u8; 3]),
}
pub fn default_binding(i: usize) -> Binding {
    Binding::Action(DEFAULTS[i].to_owned())
}
pub fn extra_slot(kind: u8, i: usize) -> Option<(usize, usize)> {
    match kind {
        5 => Some((256 + 32 * i, 32)),
        6 => Some((768 + 384 * i, 384)),
        _ => None,
    }
}
pub type Block = (usize, Vec<u8>);
fn shortcut_bytes(keys: &[(u8, u16)]) -> Vec<u8> {
    let mut buf = vec![2 * keys.len() as u8];
    for &(kind, val) in keys {
        buf.push(128 | kind);
        buf.extend(val.to_le_bytes())
    }
    for &(kind, val) in keys.iter().rev() {
        buf.push(64 | kind);
        buf.extend(val.to_le_bytes())
    }
    buf.push(check(&buf));
    buf
}
impl Binding {
    pub fn label(&self) -> String {
        match self {
            Self::Action(name) | Self::Media(name) => name.clone(),
            Self::DpiLock(n) => format!("Hold {n} DPI"),
            Self::Shortcut(v) => v.join(" + "),
            Self::Macro(m) => format!("{} ×{}", m.name, m.repeat),
            Self::Burst(0) => "Auto click".into(),
            Self::Burst(n) => format!("Burst ×{n}"),
            Self::Unknown(r) => format!("Custom {:02X?}", r),
        }
    }
    pub fn encode(&self, index: usize) -> Result<Vec<Block>> {
        ensure!(index < 6, "No such button");
        let mut blocks = vec![];
        let raw = match self {
            Self::Action(name) => {
                ACTIONS
                    .iter()
                    .find(|(k, _)| k == name)
                    .context("Invalid mouse action")?
                    .1
            }
            Self::DpiLock(n) => {
                ensure!(
                    (50..=12000).contains(n) && n % 50 == 0,
                    "DPI lock requires a multiple of 50 in 50–12000"
                );
                [10, (n / 50 - 1) as u8, 0]
            }
            Self::Burst(n) => {
                ensure!(*n <= 3, "Burst count must be 0–3");
                [4, 0, *n]
            }
            Self::Shortcut(keys) => {
                ensure!((1..=5).contains(&keys.len()), "Pick 1 to 5 shortcut keys");
                let mut codes = vec![];
                for k in keys {
                    let code = key_code(k, false)?;
                    ensure!(!codes.contains(&code), "Duplicate shortcut key");
                    codes.push(code)
                }
                blocks.push((256 + 32 * index, shortcut_bytes(&codes)));
                [5, 0, 0]
            }
            Self::Media(name) => {
                let value = MEDIA
                    .iter()
                    .find(|(k, _)| k == name)
                    .context("Unknown media command")?
                    .1;
                blocks.push((256 + 32 * index, shortcut_bytes(&[(2, value)])));
                [5, 0, 0]
            }
            Self::Macro(seq) => {
                blocks.push((768 + 384 * index, seq.encode()?));
                [6, index as u8, seq.repeat]
            }
            Self::Unknown(_) => bail!("Unknown bindings can only be preserved"),
        };
        blocks.push((96 + 4 * index, vec![raw[0], raw[1], raw[2], check(&raw)]));
        Ok(blocks)
    }
    pub fn decode(index: usize, raw: [u8; 3], data: &[u8]) -> Result<Self> {
        if let Some((name, _)) = ACTIONS.iter().find(|(_, r)| *r == raw) {
            return Ok(Self::Action((*name).into()));
        }
        match raw {
            [10, n, 0] if n < 240 => Ok(Self::DpiLock((n as u16 + 1) * 50)),
            [4, 0, n] if n <= 3 => Ok(Self::Burst(n)),
            [5, 0, 0] => {
                ensure!(
                    !data.is_empty() && (2..=10).contains(&data[0]) && data[0].is_multiple_of(2),
                    "Unexpected shortcut length"
                );
                let n = data[0] as usize;
                ensure!(
                    data.len() >= n * 3 + 2 && check(&data[..n * 3 + 2]) == 0,
                    "Shortcut checksum failed"
                );
                let mut codes = vec![];
                for p in data[1..1 + n / 2 * 3].chunks_exact(3) {
                    codes.push((p[0] & 63, u16::from_le_bytes([p[1], p[2]])))
                }
                ensure!(
                    shortcut_bytes(&codes) == data[..n * 3 + 2],
                    "Unknown shortcut"
                );
                if let [(2, v)] = codes.as_slice() {
                    let label = MEDIA
                        .iter()
                        .find(|(_, x)| x == v)
                        .context("Unknown multimedia key")?
                        .0;
                    return Ok(Self::Media(label.into()));
                }
                Ok(Self::Shortcut(
                    codes
                        .into_iter()
                        .map(|(k, v)| key_name(k, v))
                        .collect::<Result<_>>()?,
                ))
            }
            [6, i, n] if i as usize == index => Ok(Self::Macro(Sequence::decode(data, n)?)),
            _ => Ok(Self::Unknown(raw)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_motion_and_delay_round_trip() -> Result<()> {
        let mut seq = Sequence::new();
        seq.repeat = 3;
        seq.events.push(Event::Move {
            dx: -128,
            dy: 127,
            delay_ms: 0x1234,
        });
        seq.tap("Ctrl", 22);
        let bytes = seq.encode()?;
        assert_eq!(&bytes[32..37], &[0x85, 128, 127, 0x12, 0x34]);
        assert_eq!(Sequence::decode(&bytes, 3)?, seq);
        assert_eq!(seq.duration_ms(), (0x1234 + 44) * 3);
        for len in 0..bytes.len() {
            assert!(Sequence::decode(&bytes[..len], 3).is_err());
        }
        Ok(())
    }

    #[test]
    fn accepts_existing_profiles_but_rejects_mixed_events() -> Result<()> {
        let seq: Sequence = serde_json::from_str(include_str!("../examples/select-and-copy.json"))?;
        assert_eq!(Sequence::decode(&seq.encode()?, seq.repeat)?, seq);
        for value in [
            r#"{"key":"A","down":true,"delay_ms":5,"dx":1,"dy":2}"#,
            r#"{"dx":128,"dy":0,"delay_ms":5}"#,
            r#"{"dx":1,"dy":-129,"delay_ms":5}"#,
            r#"{"dx":1,"dy":2,"delay_ms":65536}"#,
        ] {
            assert!(serde_json::from_str::<Event>(value).is_err());
        }
        Ok(())
    }
}
