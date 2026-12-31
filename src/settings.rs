// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub look: String,
    /// Tesseract's code for the language on the screen.
    pub language: String,
    pub faces: bool,
    /// Delete the uncovered copy that the desktop saves by itself.
    pub remove_original: bool,
    pub delay: u32,
    pub folder: Option<PathBuf>,
    /// png or jpg
    pub format: String,
    pub video_folder: Option<PathBuf>,
    /// auto, mp4 or webm
    pub video: String,
    pub fps: u32,
    /// "none", "auto" or a PipeWire name
    pub mic: String,
    pub pc_sound: bool,
    /// The question about the Print key was answered.
    pub asked_print: bool,
    /// What the desktop's own keys were before Shot took Print.
    pub print_before: Option<Vec<String>>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            look: "modern".into(),
            language: "eng".into(),
            faces: true,
            remove_original: true,
            delay: 0,
            folder: None,
            format: "png".into(),
            video_folder: None,
            video: "auto".into(),
            fps: 30,
            mic: "none".into(),
            pc_sound: false,
            asked_print: false,
            print_before: None,
        }
    }
}

fn file() -> PathBuf {
    glib::user_config_dir().join("phosphor-shot/settings.json")
}

fn special(d: glib::UserDirectory, or: &str) -> PathBuf {
    glib::user_special_dir(d).unwrap_or_else(|| glib::home_dir().join(or))
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let f = file();
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        let _ = write(&f, &serde_json::to_string_pretty(self).unwrap_or_default());
    }
    pub fn pictures(&self) -> PathBuf {
        self.folder.clone().unwrap_or_else(|| special(glib::UserDirectory::Pictures, "Pictures").join("Screenshots"))
    }
    pub fn videos(&self) -> PathBuf {
        self.video_folder.clone().unwrap_or_else(|| special(glib::UserDirectory::Videos, "Videos").join("Screencasts"))
    }
}

/// Whole or not at all, and only for you.
fn write(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut t = path.as_os_str().to_owned();
    t.push(format!(".{}.new", std::process::id()));
    let mut f = std::fs::OpenOptions::new().create(true).truncate(true).write(true).mode(0o600).open(&t)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&t, path)
}
