//! The portable format is the profile itself, without receiver identifiers,
//! journal bytes or a reference to any external file.
use crate::{
    action::{BUTTONS, Binding, Sequence, default_binding},
    profile::{LIGHTS, PEAK, Profile, SLEEP},
    storage,
};
use anyhow::{Result, ensure};
use std::path::Path;

pub fn validate(p: &Profile) -> Result<()> {
    p.validate()?;
    ensure!(
        p.buttons.contains(&default_binding(0)),
        "Keep at least one left click assignment"
    );
    ensure!(
        !p.buttons.iter().any(|b| matches!(b, Binding::Unknown(_))),
        "Unrecognized device bindings cannot be transferred"
    );
    Ok(())
}

pub fn profile(file: &Path) -> Result<Profile> {
    let p = storage::get(file)?;
    validate(&p)?;
    Ok(p)
}

pub fn sequence(file: &Path) -> Result<Sequence> {
    let seq: Sequence = storage::get(file)?;
    seq.validate()?;
    Ok(seq)
}

pub fn sample() -> Result<Profile> {
    let p = serde_json::from_str(include_str!("../examples/everyday.json"))?;
    validate(&p)?;
    Ok(p)
}

pub fn adapt(mut p: Profile, target: &Profile) -> Result<Profile> {
    if p.boost.is_none() || target.boost.is_none() {
        p.boost = target.boost;
    }
    p.changes(target)?;
    Ok(p)
}

pub struct Difference {
    pub label: String,
    pub before: String,
    pub after: String,
}

fn rgb([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn named(options: &[(u8, &str)], value: u8) -> String {
    options
        .iter()
        .find(|x| x.0 == value)
        .map_or_else(|| value.to_string(), |x| x.1.into())
}

fn state(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

/// Both inputs are validated profiles. Compare all visible values, including
/// inactive stages and settings retained while a lighting effect is off.
pub fn differences(a: &Profile, b: &Profile) -> Vec<Difference> {
    let mut changes = Vec::new();
    macro_rules! compare {
        ($label:expr, $a:expr, $b:expr) => {{
            let (before, after) = ($a.to_string(), $b.to_string());
            if before != after {
                changes.push(Difference {
                    label: $label.into(),
                    before,
                    after,
                });
            }
        }};
    }
    macro_rules! toggle {
        ($name:expr, $field:ident) => {
            compare!($name, state(a.$field), state(b.$field))
        };
    }
    compare!("Revision", a.model, b.model);
    compare!("Polling rate (Hz)", a.rate, b.rate);
    compare!("Enabled stages", a.count, b.count);
    compare!("Active stage", a.active, b.active);
    for i in 0..a.stages.len().max(b.stages.len()) {
        let info = |p: &Profile| {
            p.stages.get(i).map_or_else(
                || "—".to_owned(),
                |s| format!("{} DPI  {}", s.dpi, rgb(s.color)),
            )
        };
        compare!(format!("Stage {}", i + 1), info(a), info(b));
    }
    toggle!("DPI indicator", wheel_on);
    let wheel = |p: &Profile| {
        if p.wheel_mode == 1 {
            "Static"
        } else {
            "Breathing"
        }
    };
    compare!("DPI effect", wheel(a), wheel(b));
    let bright = |p: &Profile| {
        crate::profile::BRIGHTNESS
            .iter()
            .position(|&n| n == p.wheel_brightness)
            .map_or(0, |n| n + 1)
    };
    compare!("DPI brightness / 10", bright(a), bright(b));
    compare!("DPI speed", a.wheel_speed, b.wheel_speed);
    toggle!("Tail light", light_on);
    compare!(
        "Tail effect",
        LIGHTS[a.light_mode as usize],
        LIGHTS[b.light_mode as usize]
    );
    compare!("Tail color", rgb(a.light_color), rgb(b.light_color));
    compare!(
        "Tail brightness / 10",
        a.light_brightness + 1,
        b.light_brightness + 1
    );
    compare!("Tail speed", a.light_speed, b.light_speed);
    toggle!("Off during movement", motion_dark);
    compare!("Debounce (ms)", a.debounce_ms, b.debounce_ms);
    compare!("Sleep", named(&SLEEP, a.sleep), named(&SLEEP, b.sleep));
    let lod = |p: &Profile| {
        if p.lod == 3 {
            "0.7".into()
        } else {
            p.lod.to_string()
        }
    };
    compare!("Lift-off distance (mm)", lod(a), lod(b));
    toggle!("Motion Sync", motion_sync);
    toggle!("Angle snapping", angle_snap);
    toggle!("Ripple control", ripple);
    toggle!("Peak mode", peak_on);
    compare!(
        "Peak timer",
        named(&PEAK, a.peak_time),
        named(&PEAK, b.peak_time)
    );
    toggle!("High power sensor", sensor_hp);
    compare!(
        "Wireless boost",
        a.boost.map_or("—", state),
        b.boost.map_or("—", state)
    );
    for (i, name) in BUTTONS.iter().enumerate() {
        let (old, new) = (&a.buttons[i], &b.buttons[i]);
        if old != new {
            let before = old.label();
            let mut after = new.label();
            if before == after {
                after.push_str(" (edited)");
            }
            compare!(*name, before, after);
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_import_and_readable_comparison() -> Result<()> {
        let sample = sample()?;
        assert!(differences(&sample, &sample).is_empty());
        let mut draft = sample.clone();
        draft.stages[1].dpi = 1500;
        draft.boost = Some(true);
        draft.light_color = [128, 0, 255];
        let d = differences(&sample, &draft);
        assert_eq!(d.len(), 3);
        assert_eq!(d[0].label, "Stage 2");
        assert!(d[0].after.starts_with("1500 DPI"));
        assert_eq!(d[1].after, "#8000FF");
        assert_eq!(d[2].before, "Off");
        draft.buttons[0] = default_binding(1);
        assert!(validate(&draft).is_err());
        draft.buttons[0] = default_binding(0);
        draft.buttons[3] = Binding::Unknown([0, 1, 2]);
        assert!(validate(&draft).is_err());
        assert!(draft.changes(&sample).is_err());
        Ok(())
    }

    #[test]
    fn a_changed_macro_with_the_same_name_is_still_visible() -> Result<()> {
        let mut p = sample()?;
        let mut seq = Sequence::new();
        seq.tap("A", 5);
        p.buttons[3] = Binding::Macro(seq.clone());
        let mut b = p.clone();
        seq.tap("B", 5);
        b.buttons[3] = Binding::Macro(seq);
        let d = differences(&p, &b);
        assert_eq!(d.len(), 1);
        assert!(d[0].after.ends_with("(edited)"));
        Ok(())
    }
}
