use crate::profile::Profile;
use serde::{Serialize, de::DeserializeOwned};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{io::Write, path::Path};

use anyhow::{Context, Result, ensure};
use std::{
    env,
    fs::{self, File, OpenOptions},
    path::PathBuf,
};

fn folder(path: &Path) -> Result<()> {
    let mut opts = fs::DirBuilder::new();
    #[cfg(unix)]
    opts.mode(0o700);
    opts.recursive(true).create(path)?;
    Ok(())
}

fn private_file() -> OpenOptions {
    let mut opts = OpenOptions::new();
    #[cfg(unix)]
    opts.mode(0o600);
    opts.write(true);
    opts
}

pub fn dir() -> Result<PathBuf> {
    #[cfg(windows)]
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .context("Missing Local AppData folder")?;
    #[cfg(not(windows))]
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .context("No config directory")?;
    config_dir(&base)
}

fn config_dir(base: &Path) -> Result<PathBuf> {
    let dir = base.join("hator-studio");
    folder(&dir)?;
    Ok(dir)
}

pub fn lock() -> Result<File> {
    let file = private_file()
        .create(true)
        .truncate(false)
        .read(true)
        .open(dir()?.join(".device.lock"))?;
    // The optional panel polls from another process. Give short status reads
    // a chance to finish without overlapping two sets of HID reports.
    for _ in 0..16 {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) => {
                std::thread::sleep(std::time::Duration::from_millis(20))
            }
            Err(fs::TryLockError::Error(e)) => return Err(e.into()),
        }
    }
    anyhow::bail!("Mouse is busy. Try again shortly")
}

pub fn put<T: Serialize>(path: &std::path::Path, data: &T) -> Result<()> {
    let parent = path.parent().context("No parent folder")?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    folder(parent)?;
    let temp = parent.join(format!(
        ".saving-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    let mut f = private_file().create_new(true).open(&temp)?;
    let result = (|| -> Result<()> {
        serde_json::to_writer_pretty(&mut f, data)?;
        f.write_all(b"\n")?;
        f.sync_all()?;
        drop(f);
        fs::rename(&temp, path)?;
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

// Exports never replace an existing file, including backups or a recovery journal.
pub fn export<T: Serialize>(path: &Path, data: &T) -> Result<()> {
    ensure!(
        path.extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("json")),
        "Choose a .json file"
    );
    let mut bytes = serde_json::to_vec_pretty(data)?;
    bytes.push(b'\n');
    let mut file = private_file()
        .create_new(true)
        .open(path)
        .with_context(|| format!("Cannot create {}. Choose a new file name", path.display()))?;
    if let Err(e) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(e.into());
    }
    Ok(())
}

pub fn get<T: DeserializeOwned>(path: &std::path::Path) -> Result<T> {
    ensure!(path.is_file(), "Expected a file at {}", path.display());
    let f = File::open(path).with_context(|| format!("Cannot open {}", path.display()))?;
    ensure!(f.metadata()?.len() <= 512 * 1024, "Profile is too large");
    Ok(serde_json::from_reader(std::io::BufReader::new(f))?)
}

pub const ORIGINAL: &str = "Original";
pub const PREVIOUS: &str = "Previous";

pub fn user_name(name: &str) -> Result<()> {
    ensure!(
        !name.trim().is_empty()
            && name.trim() == name
            && name.len() <= 80
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || " -_".contains(c)),
        "Use letters, numbers, spaces, - or _ for the profile name"
    );
    ensure!(
        ![ORIGINAL, PREVIOUS]
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name)),
        "Reserved profile name"
    );
    let upper = name.to_ascii_uppercase();
    ensure!(
        !matches!(upper.as_str(), "AUX" | "CON" | "NUL" | "PRN")
            && !["COM", "LPT"]
                .iter()
                .any(|prefix| upper
                    .strip_prefix(prefix)
                    .is_some_and(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n))),
        "This name is reserved on Windows"
    );
    Ok(())
}

pub fn path(name: &str) -> Result<PathBuf> {
    if name == ORIGINAL || name == PREVIOUS {
        return Ok(dir()?.join(format!("{name}.json")));
    }
    user_name(name)?;
    Ok(dir()?.join("profiles").join(format!("{name}.json")))
}

pub fn load(name: &str) -> Result<Profile> {
    let p: Profile = get(&path(name)?)?;
    p.validate()?;
    Ok(p)
}

pub fn save(name: &str, p: &Profile) -> Result<()> {
    user_name(name)?;
    p.validate()?;
    put(&path(name)?, p)
}

pub fn remove(name: &str) -> Result<()> {
    user_name(name)?;
    fs::remove_file(path(name)?)?;
    Ok(())
}
pub fn names() -> Result<Vec<String>> {
    let mut names = vec![];
    let folder = dir()?.join("profiles");
    if folder.is_dir() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if let Some(name) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.strip_suffix(".json"))
                && user_name(name).is_ok()
                && entry.file_type()?.is_file()
            {
                names.push(name.into())
            }
        }
    }
    names.sort();
    for name in [PREVIOUS, ORIGINAL] {
        if path(name)?.is_file() {
            names.insert(0, name.to_owned())
        }
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reopening_config_preserves_profiles_and_recovery() -> Result<()> {
        let base = env::temp_dir().join(format!("hator-test-{}", getrandom::u64()?));
        fs::create_dir(&base)?;
        let dir = config_dir(&base)?;
        assert_eq!(dir, base.join("hator-studio"));
        fs::write(dir.join("Original.json"), b"original")?;
        fs::write(dir.join("pending.json"), b"journal")?;
        let reopened = config_dir(&base)?;
        assert_eq!(fs::read(reopened.join("Original.json"))?, b"original");
        assert_eq!(fs::read(reopened.join("pending.json"))?, b"journal");
        fs::remove_dir_all(base)?;
        Ok(())
    }

    #[test]
    fn profile_names() {
        for bad in [
            "",
            "../abc",
            "..",
            "original",
            "PREVIOUS",
            "A/B",
            " A",
            "A\n",
            "a.json",
            "cOn",
            "Com1",
            "LPT²",
            "PRN",
            "NUL",
            "aux",
            "Проект🦀",
        ] {
            assert!(user_name(bad).is_err());
        }
        for good in ["Desktop", "Gaming 01", "Робота", "Мышь-1", "USB_2"] {
            assert!(user_name(good).is_ok());
        }
    }
}
