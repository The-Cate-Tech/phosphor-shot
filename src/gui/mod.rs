// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The windows. One for each picture, so a new one never pushes an unsaved one away.

mod canvas;
mod dialogs;
mod film;
mod theme;
mod update_check;
mod window;

use adw::prelude::*;
use gtk::{gio, glib};
use phosphor_shot::settings::Settings;
use phosphor_shot::APP_ID;
use std::cell::{OnceCell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;
use window::Window;

thread_local! {
    static SETTINGS: RefCell<Settings> = RefCell::new(Settings::load());
    static THEMER: OnceCell<theme::Themer> = const { OnceCell::new() };
    static WINDOWS: RefCell<Vec<Rc<Window>>> = const { RefCell::new(vec![]) };
}

pub fn settings() -> Settings {
    SETTINGS.with(|s| s.borrow().clone())
}

pub fn change<T>(f: impl FnOnce(&mut Settings) -> T) -> T {
    SETTINGS.with(|s| {
        let r = f(&mut s.borrow_mut());
        s.borrow().save();
        r
    })
}

fn look(id: &str) {
    THEMER.with(|t| t.get_or_init(theme::Themer::install).apply(id));
}

/// Slow work off the window's thread, the result back on it. `None` if Shot itself failed.
pub fn work<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(Option<T>) + 'static) {
    glib::spawn_future_local(async move { done(gio::spawn_blocking(job).await.ok()) });
}

pub fn text(s: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::builder().label(s).xalign(0.0).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).build();
    class.split(' ').filter(|c| !c.is_empty()).for_each(|c| l.add_css_class(c));
    l
}

fn new_window(app: &adw::Application) -> Rc<Window> {
    let w = Window::new(app);
    WINDOWS.with(|a| a.borrow_mut().push(w.clone()));
    w
}

fn forget(w: &Rc<Window>) {
    WINDOWS.with(|a| a.borrow_mut().retain(|x| !Rc::ptr_eq(x, w)));
}

/// Hides every window that's on the screen, and says which those were.
fn hide_all() -> Vec<Rc<Window>> {
    let all: Vec<Rc<Window>> = WINDOWS.with(|a| a.borrow().iter().filter(|w| w.on_screen()).cloned().collect());
    all.iter().for_each(|w| w.win.set_visible(false));
    all
}

/// A window without a picture, or a new one.
fn free_window(app: &adw::Application) -> Rc<Window> {
    let have = WINDOWS.with(|a| a.borrow().iter().find(|w| w.is_free()).cloned());
    have.unwrap_or_else(|| new_window(app))
}

pub fn start(args: &[String]) -> ExitCode {
    if unsafe { libc::geteuid() } == 0 && std::env::var_os("PHOSPHOR_SHOT_ROOT_IN_TESTS").is_none() {
        eprintln!("Phosphor Shot's window doesn't run as root, and doesn't need to. Start it as yourself.");
        return ExitCode::from(2);
    }
    phosphor_shot::portal::introduce();
    if gtk::init().is_err() {
        eprintln!("There's no desktop here to open a window on. In a terminal: phosphor-shot --help");
        return ExitCode::from(2);
    }
    // Window class = app ID, so the window, launcher and icon match.
    glib::set_prgname(Some(APP_ID));
    glib::set_application_name("Phosphor Shot");
    let app = adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE).build();
    app.connect_startup(|app| {
        let show = gio::SimpleAction::new("show-file", Some(glib::VariantTy::STRING));
        show.connect_activate(|_, p| {
            if let Some(p) = p.and_then(|p| p.get::<String>()) {
                gtk::FileLauncher::new(Some(&gio::File::for_path(p))).open_containing_folder(gtk::Window::NONE, gio::Cancellable::NONE, |_| {});
            }
        });
        app.add_action(&show);
        let film = gio::SimpleAction::new("show-film", None);
        let a = app.downgrade();
        film.connect_activate(move |_, _| {
            if let Some(a) = a.upgrade() {
                let w = WINDOWS.with(|l| l.borrow().iter().find(|w| w.on_film()).cloned()).unwrap_or_else(|| free_window(&a));
                w.win.present();
            }
        });
        app.add_action(&film);
        gtk::Window::set_default_icon_name(APP_ID);
        look(&settings().look);
    });
    app.connect_command_line(|app, line| {
        let a: Vec<String> = line.arguments().iter().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
        match a.first().map(String::as_str) {
            Some("capture") => {
                let wait = a.get(1).and_then(|n| n.parse().ok()).unwrap_or(0);
                free_window(app).capture(wait);
            }
            Some("record") => {
                let w = free_window(app);
                w.show_film();
                w.win.present();
            }
            Some("stop") => {
                let w = WINDOWS.with(|a| a.borrow().iter().find(|w| w.film.recording()).cloned());
                match w {
                    Some(w) => w.film.stop(&w),
                    None => {
                        eprintln!("Nothing is being recorded.");
                        return 1.into();
                    }
                }
            }
            Some(_) => {
                for f in &a {
                    let w = free_window(app);
                    w.open(&line.create_file_for_arg(f).path().unwrap_or_else(|| f.into()));
                    w.win.present();
                }
            }
            None => free_window(app).win.present(),
        }
        0.into()
    });
    let mut all = vec!["phosphor-shot".to_string()];
    all.extend(args.iter().cloned());
    let r = app.run_with_args(&all);
    ExitCode::from(r.get() as u8)
}
