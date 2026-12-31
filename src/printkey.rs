// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The Print key on GNOME. Taking it moves GNOME's own tool to Super+Print and remembers what
//! was there; giving it back puts that back.

use crate::settings::Settings;
use gtk::gio;
use gtk::gio::prelude::*;

const SHELL: (&str, &str) = ("org.gnome.shell.keybindings", "show-screenshot-ui");
const MEDIA: &str = "org.gnome.settings-daemon.plugins.media-keys";
const CUSTOM: &str = "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";
const PLACE: &str = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/phosphor-shot/";
const ASIDE: &str = "<Super>Print";

fn has(schema: &str, key: &str) -> bool {
    gio::SettingsSchemaSource::default().and_then(|s| s.lookup(schema, true)).is_some_and(|s| s.has_key(key))
}

/// Only GNOME's keys are known here.
pub fn possible() -> bool {
    has(SHELL.0, SHELL.1) && has(MEDIA, "custom-keybindings") && has(CUSTOM, "binding")
}

/// Does the Print key open Shot?
pub fn ours() -> bool {
    possible()
        && gio::Settings::new(MEDIA).strv("custom-keybindings").iter().any(|p| p == PLACE)
        && gio::Settings::with_path(CUSTOM, PLACE).string("binding") == "Print"
}

pub fn take(s: &mut Settings) -> Result<(), String> {
    if !possible() {
        return Err("Shot only knows how to set GNOME's keys. On another desktop, set a key that runs: phosphor-shot capture".into());
    }
    if ours() {
        return Ok(());
    }
    let bad = |e: gtk::glib::BoolError| format!("GNOME didn't accept the key: {}", e.message);
    let shell = gio::Settings::new(SHELL.0);
    let now: Vec<String> = shell.strv(SHELL.1).iter().map(|k| k.to_string()).collect();
    let mut next: Vec<String> = now.iter().filter(|k| *k != "Print").cloned().collect();
    if next.is_empty() {
        next.push(ASIDE.into());
    }
    s.print_before = Some(now);
    s.save();
    let k = gio::Settings::with_path(CUSTOM, PLACE);
    k.set_string("name", "Phosphor Shot").map_err(bad)?;
    k.set_string("command", "phosphor-shot capture").map_err(bad)?;
    k.set_string("binding", "Print").map_err(bad)?;
    let media = gio::Settings::new(MEDIA);
    let mut list: Vec<String> = media.strv("custom-keybindings").iter().map(|k| k.to_string()).collect();
    if !list.iter().any(|p| p == PLACE) {
        list.push(PLACE.into());
        media.set_strv("custom-keybindings", list).map_err(bad)?;
    }
    shell.set_strv(SHELL.1, next).map_err(bad)?;
    gio::Settings::sync();
    Ok(())
}

pub fn give_back(s: &mut Settings) -> Result<(), String> {
    if !possible() {
        return Err("There's no GNOME here to give the key back to.".into());
    }
    let bad = |e: gtk::glib::BoolError| format!("GNOME didn't accept the change: {}", e.message);
    let media = gio::Settings::new(MEDIA);
    let list: Vec<String> = media.strv("custom-keybindings").iter().map(|k| k.to_string()).filter(|p| p != PLACE).collect();
    media.set_strv("custom-keybindings", list).map_err(bad)?;
    let k = gio::Settings::with_path(CUSTOM, PLACE);
    ["name", "command", "binding"].iter().for_each(|n| k.reset(n));
    let shell = gio::Settings::new(SHELL.0);
    let standard: Vec<String> = shell.default_value(SHELL.1).and_then(|v| v.get()).unwrap_or_else(|| vec!["Print".into()]);
    match s.print_before.take().filter(|b| *b != standard) {
        Some(b) => shell.set_strv(SHELL.1, b).map_err(bad)?,
        None => shell.reset(SHELL.1),
    }
    gio::Settings::sync();
    s.save();
    Ok(())
}
