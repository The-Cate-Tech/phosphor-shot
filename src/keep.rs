// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Files. Never over one that's already there, and never half a file. And getting rid of the
//! uncovered original that the desktop leaves behind.

use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// An empty file under a name that's free. It's yours; nobody else can take the name.
pub fn claim(folder: &Path, name: &str, ext: &str) -> Result<(std::fs::File, PathBuf), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{} can't be used: {e}", folder.display()))?;
    for n in 1..1000 {
        let to = folder.join(if n == 1 { format!("{name}.{ext}") } else { format!("{name} ({n}).{ext}") });
        // Fails if anything is there, a dangling link too.
        match OpenOptions::new().write(true).create_new(true).mode(0o644).open(&to) {
            Ok(f) => return Ok((f, to)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("Nothing can be saved in {}: {e}", folder.display())),
        }
    }
    Err("There are already a thousand files with that name.".into())
}

pub fn save(data: &[u8], folder: &Path, name: &str, ext: &str) -> Result<PathBuf, String> {
    let (mut f, to) = claim(folder, name, ext)?;
    if let Err(e) = f.write_all(data).and_then(|_| f.sync_all()) {
        let _ = std::fs::remove_file(&to);
        return Err(format!("{} couldn't be written, so it was removed again: {e}", to.display()));
    }
    Ok(to)
}

/// To a place the person chose in a file window, which already asked about replacing.
pub fn save_as(data: &[u8], to: &Path) -> Result<(), String> {
    let bad = |e: std::io::Error| format!("{} couldn't be written: {e}", to.display());
    let mut t = to.as_os_str().to_owned();
    t.push(format!(".{}.new", std::process::id()));
    let t = PathBuf::from(t);
    let mut f = OpenOptions::new().write(true).create_new(true).mode(0o644).open(&t).map_err(bad)?;
    let r = f.write_all(data).and_then(|_| f.sync_all()).and_then(|_| std::fs::rename(&t, to));
    if r.is_err() {
        let _ = std::fs::remove_file(&t);
    }
    r.map_err(bad)
}

/// Delete the desktop's own copy of the picture Shot just asked for. Only that: an ordinary
/// file of yours, made after the question was asked, and still the one that was read.
pub fn remove_original(p: &Path, asked: SystemTime, read: &std::fs::Metadata) -> Result<(), String> {
    let m = std::fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    let same = m.is_file() && m.nlink() == 1 && m.uid() == unsafe { libc::geteuid() } && (m.dev(), m.ino()) == (read.dev(), read.ino());
    // Some file systems only keep whole seconds.
    let new = m.modified().is_ok_and(|t| t + std::time::Duration::from_secs(2) >= asked);
    if !same || !new {
        return Err("it isn't the file that was just made".into());
    }
    std::fs::remove_file(p).map_err(|e| e.to_string())
}

/// "Screenshot 2026-12-30 14-11-05"
pub fn name(what: &str) -> String {
    let now = gtk::glib::DateTime::now_local().and_then(|t| t.format("%Y-%m-%d %H-%M-%S")).map(|s| s.to_string());
    format!("{what} {}", now.unwrap_or_else(|_| "now".into()))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn folder(what: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("shot-test-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn never_writes_over_anything() {
        let d = folder("save");
        std::fs::write(d.join("x.png"), "old").unwrap();
        std::os::unix::fs::symlink("/nowhere", d.join("x (2).png")).unwrap();
        assert_eq!(save(b"new", &d, "x", "png").unwrap(), d.join("x (3).png"));
        assert_eq!(std::fs::read_to_string(d.join("x.png")).unwrap(), "old");
        save_as(b"chosen", &d.join("x.png")).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("x.png")).unwrap(), "chosen");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn deletes_only_the_new_original() {
        let d = folder("original");
        let asked = SystemTime::now();
        let p = d.join("a.png");
        std::fs::write(&p, "a").unwrap();
        let m = std::fs::metadata(&p).unwrap();
        // Swapped for something else in the meantime.
        std::fs::write(d.join("b.png"), "b").unwrap();
        std::fs::rename(d.join("b.png"), &p).unwrap();
        assert!(remove_original(&p, asked, &m).is_err() && p.exists());
        // An old picture of yours.
        let m = std::fs::metadata(&p).unwrap();
        assert!(remove_original(&p, asked + std::time::Duration::from_secs(60), &m).is_err() && p.exists());
        // A link to it.
        std::os::unix::fs::symlink(&p, d.join("l.png")).unwrap();
        assert!(remove_original(&d.join("l.png"), asked, &m).is_err() && p.exists());
        remove_original(&p, asked, &m).unwrap();
        assert!(!p.exists());
        std::fs::remove_dir_all(d).unwrap();
    }
}
