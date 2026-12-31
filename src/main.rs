#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]

mod action;
mod device;
mod gui;
mod portable;
mod profile;
mod storage;
#[cfg(target_os = "linux")]
mod tray;
#[cfg(windows)]
#[path = "tray_windows.rs"]
mod tray;
mod wire;

use action::{ACTIONS, Binding, MEDIA, parse_key};
use anyhow::{Context, Result, bail, ensure};
use device::Snapshot;
use profile::{LIGHTS, Profile};
use std::{env, path::Path};

const HELP: &str = r#"Hator Studio · Unofficial utility for the HTM640

hator                              Open the desktop app
hator demo                         Explore sample settings without a receiver
hator status [--json]              Battery, stage, DPI and rate
hator show                         Full profile and device info as JSON
hator tray                         Run the battery and DPI tray indicator
hator profiles                     List local profiles
hator save NAME                    Save the current mouse settings
hator load NAME                    Apply a local profile, Original or Previous
hator diff NAME                    Compare the mouse with a saved profile
hator apply FILE                   Apply a portable profile
hator profile check FILE           Validate a profile offline
hator profile diff FILE FILE       Compare two profiles offline
hator profile import NAME FILE     Add a profile without changing the mouse
hator profile export NAME FILE     Export a local profile to a new JSON file
hator macro check FILE             Check macro events and duration offline
hator recover                      Roll back an interrupted write
hator stage N                      Select an enabled stage (1-based)
hator stages COUNT                 Number of enabled stages
hator dpi VALUE                    Edit the selected stage
hator dpi N VALUE [RRGGBB]         Edit one stage and optionally its color
hator rate 125|250|500|1000         Polling rate in Hz
hator debounce 0..20               Debounce in ms
hator sleep 30|60|300|600|never    Inactivity in seconds
hator lod 0.7|1|2                  Lift-off distance in mm
hator sync|snap|ripple|boost on|off
hator sensor lp|hp
hator peak off|30|60|120|300|600|900
hator dark on|off                  Turn off tail light during movement
hator tail off|wave|breath|static|spectrum|flares [RRGGBB]
hator wheel off|static|breath
hator wheel|tail brightness 1..10
hator wheel|tail speed N           0..4 for wheel on revision 4, otherwise 0..9
hator bind N ACTION                See actions below. Quote names with spaces.
hator actions                      List button assignments
hator bind N key Ctrl+Shift+F      Shortcut, up to five keys
hator bind N lock 400              Hold for 400 DPI
hator bind N macro FILE            Assign a validated macro
hator bind N burst 0..3            0 for auto click
hator bind N restore               Restore button N's standard function

Button numbers are 1 left, 2 right, 3 middle, 4 back, 5 forward, 6 underside DPI.
CLI edits apply immediately. Append --dry-run to inspect the changes first.
"#;

fn color(v: &str) -> Result<[u8; 3]> {
    let s = v.trim_start_matches('#');
    ensure!(s.len() == 6 && s.is_ascii(), "Use RRGGBB");
    Ok([
        u8::from_str_radix(&s[..2], 16)?,
        u8::from_str_radix(&s[2..4], 16)?,
        u8::from_str_radix(&s[4..], 16)?,
    ])
}

fn index(s: &str, len: usize) -> Result<usize> {
    let n: usize = s.parse()?;
    ensure!((1..=len).contains(&n), "Choose 1 to {len}");
    Ok(n - 1)
}
fn toggle(s: &str) -> Result<bool> {
    match s {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => bail!("Use on or off"),
    }
}
fn edit(old: &Profile, args: &[&str]) -> Result<Profile> {
    let mut p = old.clone();
    match args {
        ["load", name] => return portable::adapt(storage::load(name)?, old),
        ["apply", file] => return portable::adapt(portable::profile(Path::new(file))?, old),
        ["stage", n] => p.active = n.parse()?,
        ["stages", n] => {
            p.count = n.parse()?;
            p.active = p.active.min(p.count);
        }
        ["dpi", value] => p.stages[p.active as usize - 1].dpi = value.parse()?,
        ["dpi", n, value] | ["dpi", n, value, _] => {
            let i = index(n, p.stages.len())?;
            p.stages[i].dpi = value.parse()?;
            if let Some(s) = args.get(3) {
                p.stages[i].color = color(s)?;
            }
        }
        ["rate", hz] => p.rate = hz.parse()?,
        ["debounce", ms] => p.debounce_ms = ms.parse()?,
        ["sleep", n] => {
            p.sleep = match *n {
                "never" => 255,
                "30" => 3,
                "60" => 6,
                "300" => 30,
                "600" => 60,
                _ => bail!("Use 30, 60, 300, 600 or never"),
            }
        }
        ["lod", v] => {
            p.lod = match *v {
                "0.7" => 3,
                "1" => 1,
                "2" => 2,
                _ => bail!("Use 0.7, 1 or 2"),
            }
        }
        ["dark", v] => p.motion_dark = toggle(v)?,
        ["peak", v] => {
            p.peak_on = *v != "off";
            if p.peak_on {
                p.peak_time = match *v {
                    "30" => 2,
                    "60" => 3,
                    "120" => 4,
                    "300" => 5,
                    "600" => 6,
                    "900" => 7,
                    _ => bail!("Use off, 30, 60, 120, 300, 600 or 900"),
                };
            }
        }
        ["sync", v] => p.motion_sync = toggle(v)?,
        ["snap", v] => p.angle_snap = toggle(v)?,
        ["ripple", v] => p.ripple = toggle(v)?,
        ["boost", v] => {
            ensure!(p.boost.is_some(), "Requires wireless mode");
            p.boost = Some(toggle(v)?);
        }
        ["sensor", v] => {
            p.sensor_hp = match *v {
                "hp" => true,
                "lp" => false,
                _ => bail!("Use hp or lp"),
            }
        }
        ["tail", "brightness", v] => p.light_brightness = index(v, 10)? as u8,
        ["wheel", "brightness", v] => p.wheel_brightness = profile::BRIGHTNESS[index(v, 10)?],
        ["tail", "speed", v] => p.light_speed = v.parse()?,
        ["wheel", "speed", v] => p.wheel_speed = v.parse()?,
        ["tail", v] | ["tail", v, _] => {
            let n = ["off", "wave", "breath", "static", "spectrum", "flares"]
                .iter()
                .position(|k| k == v)
                .context("Unknown tail mode")?;
            p.light_on = n != 0;
            if n > 0 {
                p.light_mode = n as u8;
            }
            if let Some(s) = args.get(2) {
                ensure!(
                    matches!(n, 2 | 3),
                    "Only breath and static use a fixed color"
                );
                p.light_color = color(s)?;
            }
        }
        ["wheel", v] => {
            p.wheel_on = *v != "off";
            match *v {
                "off" => {}
                "static" => p.wheel_mode = 1,
                "breath" => p.wheel_mode = 2,
                _ => bail!("Use off, static or breath"),
            }
        }
        ["bind", n, action @ ..] => {
            let i = index(n, 6)?;
            p.buttons[i] = match action {
                ["macro", file] => Binding::Macro(portable::sequence(Path::new(file))?),
                ["burst", n] => Binding::Burst(n.parse()?),
                ["restore"] => action::default_binding(i),
                ["key", keys] => {
                    Binding::Shortcut(keys.split('+').map(parse_key).collect::<Result<_>>()?)
                }
                ["lock", value] => Binding::DpiLock(value.parse()?),
                [name] => {
                    if let Some((action, _)) =
                        ACTIONS.iter().find(|a| a.0.eq_ignore_ascii_case(name))
                    {
                        Binding::Action((*action).into())
                    } else if let Some((media, _)) =
                        MEDIA.iter().find(|a| a.0.eq_ignore_ascii_case(name))
                    {
                        Binding::Media((*media).into())
                    } else {
                        bail!("Unknown assignment. Run hator actions")
                    }
                }
                _ => bail!("Use hator bind N ACTION"),
            }
        }
        _ => bail!("Unknown command or missing argument. Run hator --help"),
    }
    p.changes(old)?;
    Ok(p)
}

fn main() -> Result<()> {
    let result = run();
    #[cfg(all(windows, feature = "windows-gui"))]
    if let Err(err) = &result {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Hator Studio")
            .set_description(format!("{err:#}"))
            .show();
    }
    result
}

fn print_diff(a: &Profile, b: &Profile) {
    let differences = portable::differences(a, b);
    if differences.is_empty() {
        println!("No changes");
    }
    for d in differences {
        println!("{}    {} -> {}", d.label, d.before, d.after);
    }
}

fn run() -> Result<()> {
    let input: Vec<String> = env::args().skip(1).collect();
    let mut a: Vec<_> = input.iter().map(String::as_str).collect();
    let dry = a.last() == Some(&"--dry-run");
    if dry {
        a.pop();
        ensure!(!a.is_empty(), "Specify a change");
    }
    match a.as_slice() {
        [] => return gui::run(false),
        ["demo"] => return gui::run(true),
        ["profile", "check", file] => {
            let p = portable::profile(Path::new(file))?;
            println!(
                "Valid profile · {} DPI · {} Hz · {} stages",
                p.current().dpi,
                p.rate,
                p.count
            );
        }
        ["profile", "diff", a, b] => print_diff(
            &portable::profile(Path::new(a))?,
            &portable::profile(Path::new(b))?,
        ),
        ["profile", "import", name, file] => {
            ensure!(!dry, "Use profile check FILE to validate without saving");
            storage::user_name(name)?;
            let p = portable::profile(Path::new(file))?;
            let path = storage::path(name)?;
            ensure!(!path.try_exists()?, "Profile already exists");
            storage::save(name, &p)?;
            println!("Imported {name}");
        }
        ["profile", "export", name, file] => {
            ensure!(!dry, "Use profile export without --dry-run");
            let p = storage::load(name)?;
            portable::validate(&p)?;
            storage::export(Path::new(file), &p)?;
            println!("Exported {name}");
        }
        ["macro", "check", file] => {
            let seq = portable::sequence(Path::new(file))?;
            println!(
                "{} · {} events · {} ms total",
                seq.name,
                seq.events.len(),
                seq.duration_ms()
            );
        }
        ["macro" | "profile", ..] => bail!("Unknown file command. Run hator --help"),
        ["diff", name] => {
            let old = Snapshot::read()?.profile;
            let p = portable::adapt(storage::load(name)?, &old)?;
            print_diff(&old, &p);
        }
        ["--help" | "help" | "-h"] => print!("{HELP}"),
        ["--version" | "-V"] => println!("Hator Studio {}", env!("CARGO_PKG_VERSION")),
        ["actions"] => {
            for name in ACTIONS.iter().map(|a| a.0).chain(MEDIA.iter().map(|a| a.0)) {
                println!("{name}")
            }
        }
        ["profiles"] => {
            for s in storage::names()? {
                println!("{s}")
            }
        }
        ["tray"] => return tray::run(),
        ["recover"] => {
            ensure!(!dry, "Use recover without --dry-run");
            device::recover()?;
            println!("Restored and verified");
        }
        ["save", name] => {
            ensure!(!dry, "Use save without --dry-run");
            storage::save(name, &Snapshot::read()?.profile)?;
            println!("Saved {name}");
        }
        ["status"] | ["status", "--json"] => {
            let s = device::quick()?;
            if a.len() == 2 {
                println!("{}", serde_json::to_string(&s)?)
            } else {
                println!("{s}")
            }
        }
        ["show"] => println!("{}", serde_json::to_string_pretty(&Snapshot::read()?)?),
        args => {
            let snapshot = Snapshot::read()?;
            let p = edit(&snapshot.profile, args)?;
            if dry {
                println!("{}", serde_json::to_string_pretty(&p)?);
            } else if p == snapshot.profile {
                println!("Already set");
            } else {
                snapshot.commit(&p)?;
                println!(
                    "Verified · {} DPI · {} Hz · {}",
                    p.current().dpi,
                    p.rate,
                    LIGHTS[if p.light_on { p.light_mode as usize } else { 0 }]
                );
            }
        }
    }
    Ok(())
}
