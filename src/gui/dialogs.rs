// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use super::theme::LOOKS;
use super::window::Window;
use super::{change, look as apply_look, settings as now, text, work};
use adw::prelude::*;
use gtk::{gio, glib};
use phosphor_shot::{printkey, read, APP_ID, BYLINE, HOME_PAGE, VERSION};
use std::cell::Cell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

pub fn sheet(title: &str, width: i32) -> (adw::Dialog, gtk::Box) {
    let b = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(14)
        .margin_top(8)
        .margin_bottom(22)
        .margin_start(22)
        .margin_end(22)
        .build();
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    v.set_content(Some(&gtk::ScrolledWindow::builder().child(&b).hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).build()));
    (adw::Dialog::builder().title(title).content_width(width).child(&v).build(), b)
}

pub fn rows() -> gtk::ListBox {
    let l = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).build();
    l.add_css_class("boxed-list");
    l
}

/// A command to read and copy.
pub fn command(c: &str) -> gtk::Box {
    let b = gtk::Box::builder().spacing(8).build();
    b.add_css_class("block");
    let l = text(c, "code command");
    // Not selectable: the keyboard would land on it and select everything. There's Copy.
    l.set_hexpand(true);
    b.append(&l);
    let copy = gtk::Button::builder().icon_name("edit-copy-symbolic").tooltip_text("Copy").valign(gtk::Align::Start).build();
    copy.add_css_class("flat");
    let c = c.to_string();
    copy.connect_clicked(move |b| {
        b.clipboard().set_text(&c);
        b.set_icon_name("object-select-symbolic");
        let b = b.clone();
        glib::timeout_add_seconds_local_once(2, move || b.set_icon_name("edit-copy-symbolic"));
    });
    b.append(&copy);
    b
}

fn switch(title: &str, about: &str, on: bool, f: impl Fn(&adw::SwitchRow) + 'static) -> adw::SwitchRow {
    let r = adw::SwitchRow::builder().title(title).subtitle(about).active(on).build();
    r.connect_active_notify(f);
    r
}

fn list(title: &str, all: &[(&str, &str)], now: &str, f: impl Fn(&str) + 'static) -> adw::ComboRow {
    let names: Vec<&str> = all.iter().map(|a| a.1).collect();
    let r = adw::ComboRow::builder().title(title).model(&gtk::StringList::new(&names)).build();
    r.set_selected(all.iter().position(|a| a.0 == now).unwrap_or(0) as u32);
    let ids: Vec<String> = all.iter().map(|a| a.0.to_string()).collect();
    r.connect_selected_notify(move |r| {
        if let Some(id) = ids.get(r.selected() as usize) {
            f(id);
        }
    });
    r
}

fn folder(w: &Rc<Window>, title: &str, now: &Path, f: impl Fn(&Path) + 'static) -> adw::ActionRow {
    let r = adw::ActionRow::builder().title(title).subtitle(glib::markup_escape_text(&now.to_string_lossy())).build();
    let b = gtk::Button::builder().label("Change\u{2026}").valign(gtk::Align::Center).build();
    let (w, row, f) = (w.win.clone(), r.clone(), Rc::new(f));
    b.connect_clicked(move |_| {
        let (row, f) = (row.clone(), f.clone());
        gtk::FileDialog::builder().title("Where to save").build().select_folder(Some(&w), gio::Cancellable::NONE, move |r| {
            if let Some(p) = r.ok().and_then(|f| f.path()) {
                row.set_subtitle(&glib::markup_escape_text(&p.to_string_lossy()));
                f(&p);
            }
        });
    });
    r.add_suffix(&b);
    r
}

pub fn settings(w: &Rc<Window>) {
    let (d, b) = sheet("Settings", 560);
    let s = now();
    b.append(&text("Screenshots", "heading"));
    let l = rows();
    l.append(&switch("Look for faces too", "Finds that there is a face, not whose", s.faces, |r| change(|s| s.faces = r.is_active())));
    l.append(&switch(
        "Remove the uncovered original",
        "The desktop saves every screenshot in Pictures and on the clipboard before Shot gets it. This deletes that copy right away.",
        s.remove_original,
        |r| change(|s| s.remove_original = r.is_active()),
    ));
    let all = read::languages();
    let langs: Vec<(&str, &str)> = all.iter().map(|c| (c.as_str(), c.as_str())).collect();
    if langs.len() > 1 {
        l.append(&list("Language on the screen", &langs, &s.language, |c| change(|s| s.language = c.into())));
    }
    l.append(&list("Save as", &[("png", "PNG, exact"), ("jpg", "JPG, smaller")], &s.format, |c| change(|s| s.format = c.into())));
    l.append(&folder(w, "Screenshots go to", &s.pictures(), |p| change(|s| s.folder = Some(p.into()))));
    l.append(&folder(w, "Recordings go to", &s.videos(), |p| change(|s| s.video_folder = Some(p.into()))));
    b.append(&l);

    b.append(&text("Print key", "heading"));
    let l = rows();
    if printkey::possible() {
        let x = Rc::downgrade(w);
        let busy = Cell::new(false);
        l.append(&switch(
            "The Print key opens Shot",
            "GNOME's own tool is then on Super+Print. Switch this off before you uninstall Shot, or the key does nothing.",
            printkey::ours(),
            move |r| {
                if busy.replace(true) {
                    return;
                }
                let done = change(|s| {
                    s.asked_print = true;
                    if r.is_active() {
                        printkey::take(s)
                    } else {
                        printkey::give_back(s)
                    }
                });
                if let (Err(e), Some(w)) = (&done, x.upgrade()) {
                    w.say(e);
                    r.set_active(printkey::ours());
                }
                if let Some(w) = x.upgrade() {
                    w.print_card.set_visible(false);
                }
                busy.set(false);
            },
        ));
        b.append(&l);
    } else {
        b.append(&text("Shot can only set the key on GNOME. On another desktop, set a key that runs this:", "dim-label"));
        b.append(&command("phosphor-shot capture"));
    }

    b.append(&text("Look", "heading"));
    let l = rows();
    l.append(&list("Look", &LOOKS, &s.look, |id| {
        change(|s| s.look = id.into());
        apply_look(id);
    }));
    b.append(&l);
    b.append(&text("Reading another language needs its package. For Spanish:", "dim-label"));
    b.append(&command("sudo dnf install tesseract-langpack-spa"));
    d.present(Some(&w.win));
}

pub fn keys(w: &Rc<Window>) {
    let (d, b) = sheet("Keyboard shortcuts", 420);
    let l = rows();
    for (what, key) in [
        ("New screenshot", "Ctrl + N"),
        ("Open a picture", "Ctrl + O"),
        ("Copy", "Ctrl + C"),
        ("Save", "Ctrl + S"),
        ("Save as", "Ctrl + Shift + S"),
        ("Undo, redo", "Ctrl + Z, Ctrl + Shift + Z"),
        ("Choose, cover, blur", "1, 2, 3"),
        ("Box, arrow, text, crop", "4, 5, 6, 7"),
        ("Remove the chosen mark", "Delete"),
        ("Bigger, smaller, fit", "Ctrl + plus, Ctrl + minus, Ctrl + 0"),
        ("Settings", "Ctrl + comma"),
    ] {
        let r = adw::ActionRow::builder().title(what).build();
        r.add_suffix(&text(key, "dim-label"));
        l.append(&r);
    }
    b.append(&l);
    d.present(Some(&w.win));
}

pub fn about(w: &Rc<Window>) {
    let d = adw::AboutDialog::builder()
        .application_name("Phosphor Shot")
        .application_icon(APP_ID)
        .developer_name(BYLINE)
        .version(VERSION)
        .comments("Screenshots that cover private things before you share them, and screen recording. No telemetry, no account.")
        .website(HOME_PAGE)
        .issue_url(format!("{HOME_PAGE}/issues"))
        .copyright("\u{a9} 2026 Dennis Walter Godowsky")
        .license_type(gtk::License::Gpl30)
        .build();
    d.add_legal_section("Finding faces: libfacedetection", Some("\u{a9} 2015-2026 Shiqi Yu"), gtk::License::Bsd3, None);
    d.present(Some(&w.win));
}

/// The suite's rule: the button agrees with GNOME Software, because both ask the Phosphor
/// repository. It installs nothing and needs no password.
pub fn update_button(b: &gtk::Button) {
    let ready = Rc::new(Cell::new(false));
    b.connect_clicked(move |b| {
        if ready.get() {
            if !open_software() {
                b.set_label("In a terminal: sudo dnf upgrade phosphor-shot");
            }
            return;
        }
        b.set_sensitive(false);
        b.set_label("Asking the Phosphor repository\u{2026}");
        let (b, ready) = (b.clone(), ready.clone());
        work(check_updates, move |r| {
            b.set_sensitive(true);
            match r.unwrap_or_else(|| Err("dnf couldn't look".into())) {
                Ok(None) => b.set_label(&format!("Phosphor Shot {VERSION}: the newest")),
                Ok(Some(v)) => {
                    b.set_label(&format!("{v} is ready. Open Software"));
                    ready.set(true);
                }
                Err(e) => b.set_label(&format!("Phosphor Shot {VERSION}: {e}")),
            }
        });
    });
}

/// The suite's rule for update checks (SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages).
/// PackageKit is the service behind GNOME Software and KDE Discover: it holds the repository's
/// key, so an ordinary account gets a real answer from it. `pkcon -p get-updates` exits with 5
/// when nothing is waiting and lists "Kind  name-version-release.arch (repository)" otherwise.
/// `None`: it couldn't be asked, so dnf gets the question.
fn read_packagekit(pkg: &str, code: Option<i32>, out: &str) -> Option<Option<String>> {
    match code {
        Some(5) => Some(None),
        Some(0) => Some(out.split_whitespace().find_map(|t| {
            let v = t.strip_prefix(pkg)?.strip_prefix('-')?;
            if !v.starts_with(|c: char| c.is_ascii_digit()) {
                return None;
            }
            let v = v.rsplit(':').next().unwrap_or(v);
            Some(v.split('-').next().unwrap_or(v).to_string())
        })),
        _ => None,
    }
}

fn packagekit_update(pkg: &str) -> Option<Option<String>> {
    let o = std::process::Command::new("pkcon").args(["-p", "get-updates"]).env("LC_ALL", "C").stdin(std::process::Stdio::null()).output().ok()?;
    read_packagekit(pkg, o.status.code(), &String::from_utf8_lossy(&o.stdout))
}

/// dnf run by an ordinary account skips a signed repository whose key isn't in that account's
/// cache, and still exits with 0. That must never read as "the newest".
fn dnf_skipped(err: &str) -> bool {
    err.contains("GPG") || err.contains("Ignoring repositories")
}

/// The software manager's updates page: Discover on KDE, GNOME Software elsewhere, whichever
/// of the two is installed.
fn open_software() -> bool {
    let gnome: (&str, &[&str]) = ("gnome-software", &["--mode=updates"]);
    let kde: (&str, &[&str]) = ("plasma-discover", &["--mode", "update"]);
    let on_kde = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains("KDE"));
    let order = if on_kde { [kde, gnome] } else { [gnome, kde] };
    order.iter().any(|(app, args)| std::process::Command::new(app).args(*args).spawn().is_ok())
}

fn check_updates() -> Result<Option<String>, String> {
    if !Command::new("rpm").args(["-q", "phosphor-shot"]).output().is_ok_and(|o| o.status.success()) {
        return Err("not installed from the Phosphor repository".into());
    }
    if let Some(answer) = packagekit_update("phosphor-shot") {
        return Ok(answer);
    }
    let run = |more: &[&str]| {
        Command::new("dnf").args(["-q", "--assumeno", "check-update", "--refresh"]).env("LC_ALL", "C").args(more).arg("phosphor-shot").output()
    };
    let mut o = run(&["--disablerepo=*", "--enablerepo=phosphor"]).map_err(|e| format!("dnf didn't start: {e}"))?;
    if !matches!(o.status.code(), Some(0 | 100)) {
        o = run(&[]).map_err(|e| format!("dnf didn't start: {e}"))?;
    }
    if dnf_skipped(&String::from_utf8_lossy(&o.stderr)) {
        return Err("couldn\u{2019}t check from this account. Your software app shows any update".into());
    }
    match o.status.code() {
        Some(0) => Ok(None),
        Some(100) => {
            let t = String::from_utf8_lossy(&o.stdout);
            let v = t.lines().find(|l| l.starts_with("phosphor-shot")).and_then(|l| l.split_whitespace().nth(1)).unwrap_or("A newer version");
            Ok(Some(v.split('-').next().unwrap_or(v).into()))
        }
        _ => Err("dnf couldn't look".into()),
    }
}

#[cfg(test)]
mod update_check_tests {
    use super::{dnf_skipped, read_packagekit};

    #[test]
    fn packagekits_answers_are_understood() {
        let pk = |code, out| read_packagekit("phosphor-shot", code, out);
        assert_eq!(pk(Some(5), "There are no updates available at this time.\n"), Some(None));
        assert_eq!(pk(Some(0), "Results:\nAvailable    phosphor-shot-0.9.1-1.el10.x86_64 (phosphor)\n"), Some(Some("0.9.1".into())));
        assert_eq!(pk(Some(0), "Available phosphor-shot-1:0.9.2-3.el10.x86_64 (phosphor)"), Some(Some("0.9.2".into())));
        // Other packages' updates, and one that only starts with our name, aren't ours.
        assert_eq!(pk(Some(0), "Security bash-5.2-1.el10.x86_64 (baseos)\nAvailable phosphor-shot-extras-1.0-1.noarch (x)\n"), Some(None));
        // PackageKit not running: dnf gets the question.
        assert_eq!(pk(Some(7), ""), None);
        assert_eq!(pk(None, ""), None);
    }

    #[test]
    fn a_repository_dnf_skipped_is_never_the_newest() {
        assert!(dnf_skipped("Importing GPG key 0xA53D7305:\n From : /etc/pki/rpm-gpg/RPM-GPG-KEY-phosphor\n"));
        assert!(dnf_skipped("Ignoring repositories: phosphor"));
        assert!(!dnf_skipped(""));
    }
}
