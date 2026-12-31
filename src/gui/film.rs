// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Recording the screen.

use super::window::Window;
use super::{change, dialogs, settings, text, work};
use adw::prelude::*;
use gtk::glib;
use phosphor_shot::portal::{self, Share, CANCELLED};
use phosphor_shot::record::{self, Mic, Plan, Recorder};
use phosphor_shot::{keep, settings::Settings};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

pub const WARNING: &str = "Nothing in a recording is covered. Close what others shouldn't see, switch on Do Not Disturb, and pick one window instead of the whole screen if you can.";

pub struct Film {
    pub widget: gtk::Stack,
    mic: adw::ComboRow,
    pc: adw::SwitchRow,
    kind: adw::ComboRow,
    fps: adw::ComboRow,
    go: gtk::Button,
    clock: gtk::Label,
    with: gtk::Label,
    stop: gtk::Button,
    mics: RefCell<Vec<Mic>>,
    filling: Cell<bool>,
    now: RefCell<Option<(Recorder, Share)>>,
}

fn combo(title: &str, all: &[&str]) -> adw::ComboRow {
    adw::ComboRow::builder().title(title).model(&gtk::StringList::new(all)).build()
}

fn column() -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(16)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(16)
        .margin_end(16)
        .valign(gtk::Align::Center)
        .build()
}

const KINDS: [&str; 3] = ["auto", "mp4", "webm"];

impl Film {
    pub fn new() -> Film {
        let set = column();
        set.append(&text("Record the screen", "title-1"));
        let warn = gtk::Box::builder().spacing(10).build();
        warn.add_css_class("block");
        warn.append(&gtk::Image::builder().icon_name("dialog-warning-symbolic").valign(gtk::Align::Start).css_classes(["poor"]).build());
        let words = text(WARNING, "");
        words.set_hexpand(true);
        warn.append(&words);
        set.append(&warn);
        let l = dialogs::rows();
        let mic = combo("Microphone", &["None"]);
        let pc = adw::SwitchRow::builder().title("Sound from this PC").build();
        let kind = combo("File", &["Best for this PC", "MP4, plays everywhere", "WebM, free formats"]);
        let fps = combo("Pictures per second", &["30", "60"]);
        l.append(&mic);
        l.append(&pc);
        l.append(&kind);
        l.append(&fps);
        set.append(&l);
        let go = gtk::Button::builder().label("Choose a screen or window\u{2026}").halign(gtk::Align::Center).build();
        go.add_css_class("suggested-action");
        go.add_css_class("pill");
        set.append(&go);
        set.append(&text("Recording starts as soon as you've chosen. Shot steps aside if you record a whole screen; stop with the orange button in the top bar, or here.", "dim-label"));

        let live = column();
        live.append(&gtk::Label::builder().label("Recording").css_classes(["live"]).build());
        let clock = gtk::Label::builder().label("0:00").css_classes(["clock"]).build();
        live.append(&clock);
        let with = gtk::Label::builder().css_classes(["dim-label"]).wrap(true).build();
        live.append(&with);
        let stop = gtk::Button::builder().label("Stop and save").halign(gtk::Align::Center).build();
        stop.add_css_class("destructive-action");
        stop.add_css_class("pill");
        live.append(&stop);

        let widget = gtk::Stack::builder().vhomogeneous(false).build();
        for (name, b) in [("set", &set), ("live", &live)] {
            let c = adw::Clamp::builder().child(b).maximum_size(560).build();
            widget.add_named(&gtk::ScrolledWindow::builder().child(&c).hscrollbar_policy(gtk::PolicyType::Never).build(), Some(name));
        }
        Film { widget, mic, pc, kind, fps, go, clock, with, stop, mics: RefCell::default(), filling: Cell::new(false), now: RefCell::default() }
    }

    pub fn recording(&self) -> bool {
        self.now.borrow().is_some()
    }

    pub fn wire(&self, w: &Rc<Window>) {
        let x = Rc::downgrade(w);
        self.go.connect_clicked(move |_| {
            if let Some(w) = x.upgrade() {
                w.film.start(&w);
            }
        });
        let x = Rc::downgrade(w);
        self.stop.connect_clicked(move |_| {
            if let Some(w) = x.upgrade() {
                w.film.stop(&w);
            }
        });
        let keep = {
            let x = Rc::downgrade(w);
            move || {
                if let Some(w) = x.upgrade().filter(|w| !w.film.filling.get()) {
                    w.film.keep_choices();
                }
            }
        };
        for r in [&self.mic, &self.kind, &self.fps] {
            let k = keep.clone();
            r.connect_selected_notify(move |_| k());
        }
        self.pc.connect_active_notify(move |_| keep());
    }

    fn keep_choices(&self) {
        let mic = match self.mic.selected() {
            0 => "none".into(),
            n => self.mics.borrow().get(n as usize - 1).map_or("none".into(), |m| m.name.clone()),
        };
        change(|s: &mut Settings| {
            s.mic = mic;
            s.pc_sound = self.pc.is_active();
            s.video = KINDS[(self.kind.selected() as usize).min(2)].into();
            s.fps = if self.fps.selected() == 1 { 60 } else { 30 };
        });
    }

    /// Fill in the choices, with the microphones that are there now.
    pub fn fresh(&self, w: &Rc<Window>) {
        let s = settings();
        self.filling.set(true);
        self.pc.set_active(s.pc_sound);
        self.kind.set_selected(KINDS.iter().position(|k| *k == s.video).unwrap_or(0) as u32);
        self.fps.set_selected(u32::from(s.fps >= 60));
        self.filling.set(false);
        let x = Rc::downgrade(w);
        work(record::mics, move |m| {
            let Some(w) = x.upgrade() else { return };
            let f = &w.film;
            let m = m.unwrap_or_default();
            f.filling.set(true);
            let mut names = vec!["None".to_string()];
            names.extend(m.iter().map(|m| m.label.clone()));
            f.mic.set_model(Some(&gtk::StringList::new(&names.iter().map(String::as_str).collect::<Vec<_>>())));
            f.mic.set_selected(m.iter().position(|m| m.name == settings().mic).map_or(0, |n| n as u32 + 1));
            *f.mics.borrow_mut() = m;
            f.filling.set(false);
        });
    }

    fn start(&self, w: &Rc<Window>) {
        self.go.set_sensitive(false);
        let mic = match self.mic.selected() {
            0 => None,
            n => self.mics.borrow().get(n as usize - 1).map(|m| m.name.clone()),
        };
        let s = settings();
        let x = Rc::downgrade(w);
        glib::spawn_future_local(async move {
            let r = begin(&s, mic).await;
            let Some(w) = x.upgrade() else { return };
            let f = &w.film;
            f.go.set_sensitive(true);
            match r {
                Ok((r, share)) => {
                    f.with.set_label(&format!("{}\nNothing in it is covered.", r.encoder));
                    f.clock.set_label("0:00");
                    f.widget.set_visible_child_name("live");
                    let whole = !share.window;
                    *f.now.borrow_mut() = Some((r, share));
                    w.after_film_change();
                    if whole {
                        w.win.minimize();
                    }
                    f.watch(&w);
                }
                Err(e) if e == CANCELLED => {}
                Err(e) => w.say(&e),
            }
        });
    }

    fn watch(&self, w: &Rc<Window>) {
        let x = Rc::downgrade(w);
        glib::timeout_add_local(Duration::from_millis(400), move || {
            let Some(w) = x.upgrade() else { return glib::ControlFlow::Break };
            let mut trouble = None;
            let mut ended = false;
            {
                let now = w.film.now.borrow();
                let Some((r, share)) = now.as_ref() else { return glib::ControlFlow::Break };
                let t = r.seconds();
                w.film.clock.set_label(&if t >= 3600 {
                    format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
                } else {
                    format!("{}:{:02}", t / 60, t % 60)
                });
                // When the desktop ends the sharing, PipeWire complains too. That's no trouble.
                ended = share.ended() || ended;
                if !ended {
                    trouble = r.trouble();
                }
            }
            if ended || trouble.is_some() {
                if let Some(t) = trouble {
                    w.say(&t);
                }
                w.film.stop(&w);
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }

    pub fn stop(&self, w: &Rc<Window>) {
        let Some((r, share)) = self.now.take() else { return };
        self.widget.set_visible_child_name("set");
        self.go.set_sensitive(false);
        // On a slow PC this can take a while.
        let label = self.go.label().unwrap_or_default();
        self.go.set_label("Saving the recording\u{2026}");
        let hold = w.app.hold();
        let x = w.clone();
        work(
            move || r.stop(),
            move |r| {
                // Only now: the picture must last until the file is closed.
                drop(share);
                drop(hold);
                x.film.go.set_label(&label);
                x.film.go.set_sensitive(true);
                x.after_film_change();
                let r = r.unwrap_or_else(|| Err("Something went wrong inside Shot while saving.".into()));
                // Put away, a window can't come forward by itself on GNOME. A notification can.
                if !x.win.is_active() {
                    x.notify(&r);
                }
                match r {
                    Ok(f) => x.saved(&f),
                    Err(e) => x.say(&e),
                }
            },
        );
    }
}

async fn begin(s: &Settings, mic: Option<String>) -> Result<(Recorder, Share), String> {
    let want = s.video.clone();
    let format = gtk::gio::spawn_blocking(move || record::format(&want)).await.unwrap_or_else(|_| Err("The encoders couldn't be tried.".into()))?;
    let share = portal::share().await?;
    let (_, file) = keep::claim(&s.videos(), &keep::name("Recording"), format)?;
    let plan = Plan { format, fps: s.fps, mic, pc_sound: s.pc_sound };
    match Recorder::start(record::screen(&share), &plan, &file) {
        Ok(r) => Ok((r, share)),
        Err(e) => {
            let _ = std::fs::remove_file(&file);
            Err(e)
        }
    }
}
