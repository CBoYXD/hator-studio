use super::*;
use crate::action::{Binding, Sequence};
use std::cell::{Cell, RefCell};

struct Fake {
    bytes: RefCell<Vec<u8>>,
    boost: Cell<bool>,
    fail_at: Cell<Option<usize>>,
    writes: Cell<usize>,
}
impl Fake {
    fn new() -> Self {
        let mut bytes = vec![0xff; 3072];
        for (a, x) in [
            (0, 1),
            (2, 6),
            (4, 1),
            (10, 1),
            (76, 2),
            (78, 128),
            (80, 3),
            (82, 1),
            (167, 1),
            (169, 8),
            (171, 1),
            (173, 6),
            (175, 0),
            (177, 0),
            (179, 0),
            (181, 0),
            (183, 6),
            (185, 0),
        ] {
            bytes[a] = x;
            bytes[a + 1] = crate::wire::check(&[x]);
        }
        for i in 0..6 {
            let raw = (i as u8 + 1) * 8 - 1;
            for (a, record) in [(12 + i * 4, [raw, raw, 0]), (44 + i * 4, [255, i as u8, 0])] {
                bytes[a..a + 3].copy_from_slice(&record);
                bytes[a + 3] = crate::wire::check(&record);
            }
            let (a, button) = crate::action::default_binding(i)
                .encode(i)
                .unwrap()
                .pop()
                .unwrap();
            bytes[a..a + 4].copy_from_slice(&button);
        }
        bytes[160..167].copy_from_slice(&[1, 255, 0, 255, 7, 9, 70]);
        Self {
            bytes: RefCell::new(bytes),
            boost: Cell::new(false),
            fail_at: Cell::new(None),
            writes: Cell::new(0),
        }
    }
}
impl Memory for Fake {
    fn read(&self, a: usize, n: usize) -> Result<Vec<u8>> {
        Ok(self.bytes.borrow()[a..a + n].to_vec())
    }
    fn write(&self, a: usize, d: &[u8]) -> Result<()> {
        let count = self.writes.get();
        self.writes.set(count + 1);
        ensure!(Some(count) != self.fail_at.get(), "Simulated disconnection");
        assert!((1..=10).contains(&d.len()));
        self.bytes.borrow_mut()[a..a + d.len()].copy_from_slice(d);
        Ok(())
    }
    fn boost(&self) -> Result<Option<bool>> {
        Ok(Some(self.boost.get()))
    }
    fn set_boost(&self, v: bool) -> Result<()> {
        self.boost.set(v);
        Ok(())
    }
}

fn draft(before: &Profile) -> Profile {
    let mut p = before.clone();
    p.active = 1;
    p.count = 1;
    p.stages[0].dpi = 12000;
    p.stages[0].color = [255, 255, 255];
    p.rate = 250;
    p.wheel_on = false;
    p.wheel_speed = 1;
    p.wheel_mode = 1;
    p.wheel_brightness = 255;
    p.light_on = false;
    p.light_color = [68, 33, 22];
    p.light_mode = 3;
    p.light_speed = 1;
    p.light_brightness = 5;
    p.debounce_ms = 2;
    p.sleep = 255;
    p.motion_sync = false;
    p.angle_snap = true;
    p.ripple = true;
    p.lod = 3;
    p.motion_dark = true;
    p.sensor_hp = true;
    p.peak_time = 7;
    p.peak_on = true;
    p.boost = Some(true);
    let mut seq = Sequence::new();
    seq.name = "Тест".into();
    seq.repeat = 2;
    for k in ["Ctrl", "C", "Mouse5", "A", "F4", "Left"] {
        seq.tap(k, 1234)
    }
    p.buttons[1] = Binding::Shortcut(vec!["Ctrl".into(), "Shift".into(), "A".into()]);
    p.buttons[2] = Binding::Media("Mute".into());
    p.buttons[3] = Binding::DpiLock(400);
    p.buttons[4] = Binding::Burst(3);
    p.buttons[5] = Binding::Macro(seq);
    p
}

#[test]
fn apply_recover_and_reapply() -> Result<()> {
    let m = Fake::new();
    let bytes = m.bytes.borrow().clone();
    let before = read_profile(&m, 4)?;
    let after = draft(&before);
    let tx = Transaction::prepare(&m, &before, &after)?;
    tx.apply(&m)?;
    assert_eq!(read_profile(&m, 4)?, after);
    let saved = serde_json::to_vec(&tx)?;
    serde_json::from_slice::<Transaction>(&saved)?.revert(&m)?;
    assert_eq!(m.bytes.borrow()[..256], bytes[..256]);
    assert_eq!(m.read(768 + 384 * 5 + 31, 2)?, [0, 85]);
    let tx = Transaction::prepare(&m, &before, &after)?;
    tx.apply(&m)?;
    Ok(())
}

#[test]
fn disconnect_at_every_packet() -> Result<()> {
    for fail in 0..100 {
        let m = Fake::new();
        let before = read_profile(&m, 4)?;
        let bytes = m.bytes.borrow().clone();
        let tx = Transaction::prepare(&m, &before, &draft(&before))?;
        m.fail_at.set(Some(fail));
        let result = tx.apply(&m);
        m.fail_at.set(None);
        tx.revert(&m)?;
        assert_eq!(
            m.bytes.borrow()[..256],
            bytes[..256],
            "failed after packet {fail}"
        );
        if result.is_ok() {
            assert!(fail > 30);
            return Ok(());
        }
    }
    bail!("No successful transaction")
}

#[test]
fn reject_illegal_profile_and_conflicts() -> Result<()> {
    let m = Fake::new();
    let p = read_profile(&m, 4)?;
    let mut next = p.clone();
    next.buttons[0] = Binding::Action("Back".to_string());
    assert!(Transaction::prepare(&m, &p, &next).is_err());
    next = p.clone();
    next.active = 7;
    assert!(next.validate().is_err());
    next = p.clone();
    next.rate = 4000;
    assert!(next.validate().is_err());
    next = p.clone();
    next.rate = 500;
    let tx = Transaction::prepare(&m, &p, &next)?;
    m.bytes.borrow_mut()[0] = 4;
    assert!(tx.apply(&m).is_err());
    assert!(tx.revert(&m).is_err());
    assert_eq!(m.writes.get(), 0);
    assert!(read_profile(&m, 4).is_err());
    Ok(())
}

#[test]
fn roundtrip_all_buttons() -> Result<()> {
    use crate::action::*;
    for b in ACTIONS
        .iter()
        .map(|x| Binding::Action(x.0.into()))
        .chain(MEDIA.iter().map(|x| Binding::Media(x.0.into())))
        .chain(keys(false).map(|key| Binding::Shortcut(vec![key.into()])))
    {
        let mut blocks = b.encode(5)?;
        let (_, raw) = blocks.pop().unwrap();
        let extra = blocks.pop().unwrap_or_default().1;
        assert_eq!(Binding::decode(5, raw[..3].try_into()?, &extra)?, b);
    }
    Ok(())
}

#[test]
fn validates_shortcuts_and_macro_boundaries() -> Result<()> {
    let mut seq = Sequence::new();
    seq.name = "a".repeat(30);
    seq.repeat = 255;
    for _ in 0..35 {
        seq.tap("X", 65535);
    }
    let b = Binding::Macro(seq.clone());
    let blocks = b.encode(4)?;
    assert_eq!(blocks[0].1.len(), 383);
    assert_eq!(Binding::decode(4, [6, 4, 255], &blocks[0].1)?, b);
    seq.events.pop();
    assert!(seq.validate().is_err());
    seq.tap("X", 45);
    assert!(seq.validate().is_err());
    seq.name = "ж".repeat(16);
    seq.events.clear();
    seq.tap("X", 20);
    assert!(seq.validate().is_err());
    for list in [
        vec![],
        vec!["A"; 2],
        vec!["Shift", "Ctrl", "Alt", "A", "B", "C"],
        vec!["Mouse1"],
    ] {
        assert!(
            Binding::Shortcut(list.into_iter().map(str::to_owned).collect())
                .encode(3)
                .is_err()
        );
    }
    assert_eq!(
        Binding::Media("Mute".into()).encode(4)?[0],
        (384, vec![2, 130, 226, 0, 66, 226, 0, 203])
    );
    Ok(())
}

#[test]
fn only_modified_fields_and_left_click_first() -> Result<()> {
    let m = Fake::new();
    let before = read_profile(&m, 4)?;
    assert!(before.changes(&before)?.is_empty());
    let mut p = before.clone();
    p.buttons.swap(0, 1);
    let moves = p.changes(&before)?;
    assert_eq!(moves[0].0, 100);
    assert_eq!(moves[1].0, 96);
    let mut p = before.clone();
    p.stages[0].dpi = 800;
    assert_eq!(p.changes(&before)?, vec![(12, vec![15, 15, 0, 55])]);
    p.stages[0].dpi = 10050;
    assert!(p.changes(&before).is_err());
    Ok(())
}

#[test]
fn reject_untrusted_recovery_address() -> Result<()> {
    let m = Fake::new();
    let before = read_profile(&m, 4)?;
    let mut tx = Transaction::prepare(&m, &before, &draft(&before))?;
    tx.saved[0].0 = 5000;
    assert!(tx.revert(&m).is_err());
    assert_eq!(m.writes.get(), 0);
    Ok(())
}

#[test]
fn restore_long_macro_after_shorter_assignment() -> Result<()> {
    let m = Fake::new();
    let p = read_profile(&m, 4)?;
    let old = draft(&p);
    Transaction::prepare(&m, &p, &old)?.apply(&m)?;
    let mut short = old.clone();
    let mut seq = Sequence::new();
    seq.tap("Y", 30);
    short.buttons[5] = Binding::Macro(seq);
    let tx = Transaction::prepare(&m, &old, &short)?;
    tx.apply(&m)?;
    tx.revert(&m)?;
    assert_eq!(read_profile(&m, 4)?, old);
    Ok(())
}

#[test]
fn cli_plan_and_bad_inputs() -> Result<()> {
    let m = Fake::new();
    let before = read_profile(&m, 4)?;
    for args in [
        vec!["stages", "0"],
        vec!["stage", "-1"],
        vec!["dpi", "0", "1200"],
        vec!["rate", "4000"],
        vec!["tail", "static", "12345z"],
        vec!["bind", "1", "Disabled"],
        vec!["bind", "3", "key", "Ctrl+Ctrl"],
    ] {
        assert!(crate::edit(&before, &args).is_err(), "{args:?}");
    }
    let p = crate::edit(&before, &["dpi", "4", "1600", "#fFaA22"])?;
    assert_eq!(p.stages[3].color, [255, 170, 34]);
    let p = crate::edit(&before, &["bind", "4", "key", "Ctrl+Shift+C"])?;
    assert_eq!(p.buttons[3].label(), "Ctrl + Shift + C");
    assert_eq!(m.writes.get(), 0);
    Ok(())
}

#[test]
fn recovery_validates_the_entire_before_image_prior_to_writing() -> Result<()> {
    let m = Fake::new();
    let before = read_profile(&m, 4)?;
    let mut after = before.clone();
    after.rate = 500;
    after.boost = Some(true);
    let mut tx = Transaction::prepare(&m, &before, &after)?;
    tx.apply(&m)?;
    let prior_writes = m.writes.get();
    // A plausible but unrelated value with its own valid checksum.
    tx.saved[0].1 = vec![8, crate::wire::check(&[8])];
    assert!(tx.revert(&m).is_err());
    assert_eq!(m.writes.get(), prior_writes);
    assert_eq!(read_profile(&m, 4)?, after);
    Ok(())
}

#[test]
fn invalid_boolean_is_not_silently_treated_as_off() -> Result<()> {
    let m = Fake::new();
    m.bytes.borrow_mut()[171..173].copy_from_slice(&[2, crate::wire::check(&[2])]);
    assert!(read_profile(&m, 4).is_err());
    assert_eq!(m.writes.get(), 0);
    Ok(())
}

#[test]
fn extra_cli_controls_match_the_gui_limits() -> Result<()> {
    let p = crate::portable::sample()?;
    assert_eq!(crate::edit(&p, &["peak", "900"])?.peak_time, 7);
    assert!(!crate::edit(&p, &["peak", "off"])?.peak_on);
    assert_eq!(
        crate::edit(&p, &["tail", "brightness", "1"])?.light_brightness,
        0
    );
    assert_eq!(
        crate::edit(&p, &["wheel", "brightness", "10"])?.wheel_brightness,
        255
    );
    assert_eq!(
        crate::edit(&p, &["bind", "4", "burst", "2"])?.buttons[3],
        Binding::Burst(2)
    );
    for args in [
        vec!["tail", "brightness", "0"],
        vec!["wheel", "brightness", "11"],
        vec!["wheel", "speed", "5"],
        vec!["peak", "10"],
        vec!["bind", "5", "burst", "4"],
    ] {
        assert!(crate::edit(&p, &args).is_err(), "{args:?}");
    }
    Ok(())
}
