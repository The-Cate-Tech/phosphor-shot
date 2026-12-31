// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
use super::canvas::{bounds, Canvas, Did, Tool};
use super::film::Film;
use super::{change, dialogs, forget, free_window, settings, text, work};
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use image::RgbaImage;
use phosphor_shot::find::{private, Found, Kind};
use phosphor_shot::picture::{bytes, draw, open, scale, Mark, Rect, Work, COLORS};
use phosphor_shot::portal::{self, CANCELLED};
use phosphor_shot::run::Stop;
use phosphor_shot::{faces, keep, own, printkey, read, APP_ID, BYLINE, VERSION};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

const TOOLS: [(Tool, &str, &str, &str); 7] = [
    (Tool::Choose, "choose", "Choose", "Click a box to cover or uncover it (1)"),
    (Tool::Cover, "cover", "Cover", "Solid box. What's under it is gone from the saved picture (2)"),
    (Tool::Blur, "blur", "Blur", "Softer to look at, but blurred text can sometimes be worked out. Use Cover for private things (3)"),
    (Tool::Frame, "box", "Box", "Draw a box around something (4)"),
    (Tool::Arrow, "arrow", "Arrow", "Drag from the start to what it points at (5)"),
    (Tool::Text, "text", "Text", "Click where the text should go (6)"),
    (Tool::Crop, "crop", "Crop", "Drag around the part to keep (7)"),
];

pub struct Window {
    pub app: adw::Application,
    pub win: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    pages: gtk::Stack,
    pub film: Film,
    canvas: Canvas,
    pub print_card: gtk::Box,
    status: gtk::Label,
    spinner: gtk::Spinner,
    all_on: gtk::Button,
    list: gtk::ListBox,
    copy_button: gtk::Button,
    save_button: gtk::Button,
    new_button: gtk::Button,
    crop_off: gtk::Button,
    tool_buttons: Vec<gtk::ToggleButton>,
    actions: gio::SimpleActionGroup,
    /// Where the text goes that's being typed. One popover for all of them: making and
    /// removing one each time crashed GTK.
    typing: Cell<Option<(f64, f64)>>,
    type_box: gtk::Popover,
    entry: gtk::Entry,

    base: RefCell<Option<Arc<RgbaImage>>>,
    name: RefCell<String>,
    state: RefCell<Work>,
    past: RefCell<Vec<Work>>,
    future: RefCell<Vec<Work>>,
    /// The last state that was saved or copied.
    kept: RefCell<Option<Work>>,
    looking: Cell<bool>,
    stop: RefCell<Stop>,
    drawn: Cell<u64>,
    /// The desktop's uncovered copy may still be on the clipboard.
    clean_clipboard: Cell<bool>,
    closing: Cell<bool>,
}

fn texture(i: &RgbaImage) -> gdk::Texture {
    let (w, h) = i.dimensions();
    gdk::MemoryTexture::new(w as i32, h as i32, gdk::MemoryFormat::R8g8b8a8, &glib::Bytes::from(i.as_raw()), w as usize * 4).upcast()
}

fn icon(name: &str) -> String {
    format!("{APP_ID}-{name}-symbolic")
}

fn pill(label: &str, action: &str, main: bool) -> gtk::Button {
    let b = gtk::Button::builder().label(label).action_name(action).halign(gtk::Align::Center).width_request(240).build();
    b.add_css_class("pill");
    if main {
        b.add_css_class("suggested-action");
    }
    b
}

impl Window {
    pub fn new(app: &adw::Application) -> Rc<Window> {
        let win = adw::ApplicationWindow::builder()
            .application(app)
            .title("Phosphor Shot")
            .default_width(1120)
            .default_height(760)
            .width_request(450)
            .height_request(420)
            .build();

        // First page
        let start = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(20)
            .margin_bottom(24)
            .margin_start(16)
            .margin_end(16)
            .valign(gtk::Align::Center)
            .build();
        start.append(&gtk::Image::builder().icon_name(APP_ID).pixel_size(112).build());
        start.append(
            &gtk::Label::builder()
                .label("Share the screen, not your secrets")
                .css_classes(["title-1"])
                .wrap(true)
                .justify(gtk::Justification::Center)
                .build(),
        );
        start.append(
            &gtk::Label::builder()
                .label("Shot looks for email addresses, passwords, phone numbers, IP addresses and faces, and covers them before you save or copy.")
                .css_classes(["dim-label"])
                .wrap(true)
                .justify(gtk::Justification::Center)
                .margin_bottom(10)
                .build(),
        );
        start.append(&pill("Take a screenshot", "win.capture", true));
        start.append(&pill("Record the screen", "win.film", false));
        start.append(&pill("Open a picture\u{2026}", "win.open", false));
        let delay = gtk::DropDown::from_strings(&["Right away", "After 3 seconds", "After 10 seconds"]);
        delay.set_halign(gtk::Align::Center);
        delay.set_tooltip_text(Some("Time to open a menu before the screenshot"));
        delay.set_selected(match settings().delay {
            0 => 0,
            1..=5 => 1,
            _ => 2,
        });
        delay.connect_selected_notify(|d| change(|s| s.delay = [0, 3, 10][(d.selected() as usize).min(2)]));
        start.append(&delay);
        let print_card = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).margin_top(14).visible(false).build();
        print_card.add_css_class("block");
        print_card.append(&text("Open Shot with the Print key?", "heading"));
        print_card
            .append(&text("GNOME's own screenshot tool then moves to Super+Print. You can give the key back in Settings at any time.", "dim-label"));
        let answers = gtk::Box::builder().spacing(8).build();
        let yes = gtk::Button::builder().label("Use it for Shot").action_name("win.print-yes").build();
        yes.add_css_class("suggested-action");
        answers.append(&yes);
        answers.append(&gtk::Button::builder().label("Leave it with GNOME").action_name("win.print-no").build());
        print_card.append(&answers);
        start.append(&print_card);
        let start = gtk::ScrolledWindow::builder()
            .child(&adw::Clamp::builder().child(&start).maximum_size(520).build())
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();

        // The picture
        let canvas = Canvas::new();
        let bar = gtk::Box::builder()
            .spacing(2)
            .margin_top(5)
            .margin_bottom(5)
            .margin_start(8)
            .margin_end(8)
            .halign(gtk::Align::Center)
            .hexpand(true)
            .build();
        let mut tool_buttons: Vec<gtk::ToggleButton> = vec![];
        for (_, i, label, tip) in TOOLS {
            let inside = gtk::Box::builder().spacing(6).build();
            inside.append(&gtk::Image::from_icon_name(&icon(i)));
            inside.append(&gtk::Label::new(Some(label)));
            let b = gtk::ToggleButton::builder().child(&inside).tooltip_text(tip).build();
            b.add_css_class("flat");
            b.add_css_class("tool");
            b.set_group(tool_buttons.first());
            bar.append(&b);
            tool_buttons.push(b);
        }
        tool_buttons[0].set_active(true);
        let dots = gtk::Box::builder().spacing(6).margin_top(6).margin_bottom(6).margin_start(6).margin_end(6).build();
        let swatch = gtk::Box::builder().width_request(18).height_request(18).valign(gtk::Align::Center).css_classes(["dot", "c0"]).build();
        let pop = gtk::Popover::builder().child(&dots).build();
        let mut first: Option<gtk::ToggleButton> = None;
        for (n, (name, c)) in COLORS.iter().enumerate() {
            let b = gtk::ToggleButton::builder()
                .tooltip_text(*name)
                .valign(gtk::Align::Center)
                .active(n == 0)
                .css_classes(["dot".to_string(), format!("c{n}")])
                .build();
            b.set_group(first.as_ref());
            let (color, sw, p) = (canvas.color.clone(), swatch.clone(), pop.clone());
            b.connect_toggled(move |b| {
                if b.is_active() {
                    color.set(*c);
                    sw.set_css_classes(&["dot", &format!("c{n}")]);
                    p.popdown();
                }
            });
            dots.append(&b);
            first.get_or_insert(b);
        }
        let colors =
            gtk::MenuButton::builder().child(&swatch).popover(&pop).tooltip_text("Color of boxes, arrows and text").css_classes(["flat"]).build();
        bar.append(&colors);
        bar.append(&gtk::Separator::builder().orientation(gtk::Orientation::Vertical).margin_start(4).margin_end(4).build());
        for (i, tip, a) in [("edit-undo-symbolic", "Undo (Ctrl+Z)", "win.undo"), ("edit-redo-symbolic", "Redo (Ctrl+Shift+Z)", "win.redo")] {
            let b = gtk::Button::builder().icon_name(i).tooltip_text(tip).action_name(a).build();
            b.add_css_class("flat");
            bar.append(&b);
        }
        let crop_off =
            gtk::Button::builder().label("Whole picture").tooltip_text("Take the crop off").action_name("win.crop-off").visible(false).build();
        crop_off.add_css_class("flat");
        bar.append(&crop_off);
        let bar = gtk::ScrolledWindow::builder().child(&bar).vscrollbar_policy(gtk::PolicyType::Never).build();
        let middle = gtk::Box::new(gtk::Orientation::Vertical, 0);
        middle.append(&bar);
        middle.append(&canvas.widget);

        let side = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(14)
            .margin_bottom(14)
            .margin_start(14)
            .margin_end(14)
            .build();
        let head = gtk::Box::builder().spacing(8).build();
        let spinner = gtk::Spinner::new();
        head.append(&spinner);
        let status = text("", "heading");
        status.set_hexpand(true);
        head.append(&status);
        side.append(&head);
        side.append(&text("Shot can miss things. Look the picture over before you share it, and cover the rest by hand.", "dim-label"));
        let all_on = gtk::Button::builder().label("Uncover all").halign(gtk::Align::Start).visible(false).action_name("win.all").build();
        side.append(&all_on);
        let list = dialogs::rows();
        list.set_visible(false);
        side.append(&list);
        let side = gtk::ScrolledWindow::builder().child(&side).hscrollbar_policy(gtk::PolicyType::Never).build();
        let split = adw::OverlaySplitView::builder()
            .sidebar(&side)
            .content(&middle)
            .sidebar_position(gtk::PackType::End)
            .min_sidebar_width(270.0)
            .max_sidebar_width(330.0)
            .sidebar_width_fraction(0.28)
            .build();

        let entry = gtk::Entry::builder().placeholder_text("Text, then Enter").width_chars(28).build();
        let type_box = gtk::Popover::builder().child(&entry).build();
        type_box.set_parent(&canvas.over);

        let film = Film::new();
        let pages = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).hexpand(true).vexpand(true).build();
        pages.add_named(&start, Some("start"));
        pages.add_named(&split, Some("picture"));
        pages.add_named(&film.widget, Some("film"));

        let header = adw::HeaderBar::new();
        let new_button =
            gtk::Button::builder().label("New").tooltip_text("Another screenshot (Ctrl+N)").action_name("win.home").visible(false).build();
        header.pack_start(&new_button);
        let toggle =
            gtk::ToggleButton::builder().icon_name("sidebar-show-right-symbolic").tooltip_text("What was found").active(true).visible(false).build();
        toggle.bind_property("active", &split, "show-sidebar").bidirectional().sync_create().build();
        let menu = gio::Menu::new();
        for part in [
            &[("Open a picture\u{2026}", "win.open"), ("Save as\u{2026}", "win.save-as")][..],
            &[("Settings", "win.settings"), ("Keyboard shortcuts", "win.keys"), ("About Phosphor Shot", "win.about")],
        ] {
            let m = gio::Menu::new();
            part.iter().for_each(|(l, a)| m.append(Some(l), Some(a)));
            menu.append_section(None, &m);
        }
        header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).tooltip_text("Menu").build());
        let save_button =
            gtk::Button::builder().label("Save").tooltip_text("Save the covered picture (Ctrl+S)").action_name("win.save").visible(false).build();
        save_button.add_css_class("suggested-action");
        header.pack_end(&save_button);
        let copy_button =
            gtk::Button::builder().label("Copy").tooltip_text("Copy the covered picture (Ctrl+C)").action_name("win.copy").visible(false).build();
        copy_button.add_css_class("suggested-action");
        header.pack_end(&copy_button);
        header.pack_end(&toggle);

        let foot = gtk::Box::builder().spacing(8).margin_start(8).margin_end(12).margin_top(2).margin_bottom(3).build();
        let version = gtk::Button::builder().label(format!("Phosphor Shot {VERSION}")).tooltip_text("Check for updates").build();
        version.add_css_class("flat");
        version.add_css_class("by-line");
        dialogs::update_button(&version);
        foot.append(&version);
        let by = text(BYLINE, "by-line");
        by.set_hexpand(true);
        by.set_halign(gtk::Align::End);
        by.set_wrap(false);
        by.set_ellipsize(gtk::pango::EllipsizeMode::End);
        foot.append(&by);

        let all = adw::ToolbarView::new();
        all.add_top_bar(&header);
        all.set_content(Some(&pages));
        all.add_bottom_bar(&foot);
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&all));
        win.set_content(Some(&toasts));
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 820sp").unwrap());
        narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
        narrow.add_setter(&toggle, "visible", Some(&true.to_value()));
        win.add_breakpoint(narrow);
        // The last one that fits wins, so this one repeats the first.
        let small = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 560sp").unwrap());
        small.add_setter(&split, "collapsed", Some(&true.to_value()));
        small.add_setter(&toggle, "visible", Some(&true.to_value()));
        small.add_setter(&header, "show-title", Some(&false.to_value()));
        win.add_breakpoint(small);

        let w = Rc::new(Window {
            app: app.clone(),
            win,
            toasts,
            pages,
            film,
            canvas,
            print_card,
            status,
            spinner,
            all_on,
            list,
            copy_button,
            save_button,
            new_button,
            crop_off,
            tool_buttons,
            actions: gio::SimpleActionGroup::new(),
            typing: Cell::new(None),
            type_box,
            entry,
            base: RefCell::default(),
            name: RefCell::default(),
            state: RefCell::default(),
            past: RefCell::default(),
            future: RefCell::default(),
            kept: RefCell::default(),
            looking: Cell::new(false),
            stop: RefCell::default(),
            drawn: Cell::new(0),
            clean_clipboard: Cell::new(false),
            closing: Cell::new(false),
        });
        w.wire();
        w.film.wire(&w);
        w.print_card.set_visible(!settings().asked_print && printkey::possible() && !printkey::ours());
        w.refresh();
        w
    }

    fn act(self: &Rc<Self>, name: &str, keys: &[&str], f: impl Fn(&Rc<Window>) + 'static) {
        let a = gio::SimpleAction::new(name, None);
        let x = Rc::downgrade(self);
        a.connect_activate(move |_, _| {
            if let Some(w) = x.upgrade() {
                f(&w);
            }
        });
        self.actions.add_action(&a);
        if !keys.is_empty() {
            self.app.set_accels_for_action(&format!("win.{name}"), keys);
        }
    }

    fn wire(self: &Rc<Self>) {
        self.act("capture", &["<Ctrl>n"], |w| {
            let to = if w.is_free() { w.clone() } else { free_window(&w.app) };
            to.capture(settings().delay);
        });
        self.act("home", &[], |w| {
            // The picture stays in its own window until it's saved.
            let to = if w.unsaved() {
                free_window(&w.app)
            } else {
                w.clear();
                w.clone()
            };
            to.win.present();
        });
        self.act("film", &[], |w| {
            w.show_film();
        });
        self.act("open", &["<Ctrl>o"], |w| w.ask_open());
        self.act("save", &["<Ctrl>s"], |w| w.save());
        self.act("save-as", &["<Ctrl><Shift>s"], |w| w.save_as());
        self.act("copy", &["<Ctrl>c"], |w| w.copy());
        self.act("undo", &["<Ctrl>z"], |w| w.travel(&w.past, &w.future));
        self.act("redo", &["<Ctrl><Shift>z"], |w| w.travel(&w.future, &w.past));
        self.act("all", &[], |w| {
            let on = w.state.borrow().covered() == 0;
            w.edit(|s| s.found.iter_mut().for_each(|f| f.on = on));
        });
        self.act("crop-off", &[], |w| w.edit(|s| s.crop = None));
        self.act("settings", &["<Ctrl>comma"], dialogs::settings);
        self.act("keys", &["<Ctrl>question"], dialogs::keys);
        self.act("about", &[], dialogs::about);
        self.act("bigger", &["<Ctrl>plus", "<Ctrl>equal"], |w| w.canvas.step_zoom(1.25));
        self.act("smaller", &["<Ctrl>minus"], |w| w.canvas.step_zoom(0.8));
        self.act("fit", &["<Ctrl>0"], |w| w.canvas.set_zoom(None));
        self.act("print-yes", &[], |w| {
            let r = change(|s| {
                s.asked_print = true;
                printkey::take(s)
            });
            w.print_card.set_visible(false);
            w.say(&r.err().unwrap_or("The Print key opens Shot now. GNOME's own tool is on Super+Print.".into()));
        });
        self.act("print-no", &[], |w| {
            change(|s| s.asked_print = true);
            w.print_card.set_visible(false);
        });
        self.win.insert_action_group("win", Some(&self.actions));

        for (n, (t, ..)) in TOOLS.iter().enumerate() {
            let x = Rc::downgrade(self);
            self.tool_buttons[n].connect_toggled(move |b| {
                if let Some(w) = x.upgrade().filter(|_| b.is_active()) {
                    w.canvas.use_tool(*t);
                }
            });
        }
        let x = Rc::downgrade(self);
        self.canvas.wire(move |d| {
            if let Some(w) = x.upgrade() {
                w.did(d);
            }
        });
        // Single keys only while the picture has the keyboard, so that typing text works.
        let k = gtk::EventControllerKey::new();
        let x = Rc::downgrade(self);
        k.connect_key_pressed(move |_, key, _, mods| {
            let Some(w) = x.upgrade().filter(|_| !mods.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK)) else {
                return glib::Propagation::Proceed;
            };
            if let Some(n) = key.to_unicode().and_then(|c| c.to_digit(10)).filter(|n| (1..=7).contains(n)) {
                w.tool_buttons[n as usize - 1].set_active(true);
                return glib::Propagation::Stop;
            }
            if let (gdk::Key::Delete | gdk::Key::BackSpace, Some(n)) = (key, w.canvas.chosen.get()) {
                w.canvas.chosen.set(None);
                w.edit(|s| {
                    s.marks.remove(n);
                });
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        self.canvas.over.add_controller(k);
        let z = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        z.set_propagation_phase(gtk::PropagationPhase::Capture);
        let x = Rc::downgrade(self);
        z.connect_scroll(move |c, _, dy| {
            if c.current_event_state().contains(gdk::ModifierType::CONTROL_MASK) {
                if let Some(w) = x.upgrade() {
                    w.canvas.step_zoom(if dy < 0.0 { 1.15 } else { 0.87 });
                }
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        self.canvas.widget.add_controller(z);
        let x = Rc::downgrade(self);
        self.entry.connect_activate(move |e| {
            let Some(w) = x.upgrade() else { return };
            let (t, at) = (e.text().trim().to_string(), w.typing.take());
            w.type_box.popdown();
            if let Some(at) = at.filter(|_| !t.is_empty()) {
                let c = w.canvas.color.get();
                w.edit(|s| s.marks.push(Mark::Text(at, t, c)));
            }
        });
        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        let x = Rc::downgrade(self);
        drop.connect_drop(move |_, v, _, _| {
            let (Some(w), Ok(l)) = (x.upgrade(), v.get::<gdk::FileList>()) else { return false };
            for f in l.files().into_iter().filter_map(|f| f.path()) {
                let to = if w.is_free() { w.clone() } else { free_window(&w.app) };
                to.open(&f);
                to.win.present();
            }
            true
        });
        self.win.add_controller(drop);
        let x = Rc::downgrade(self);
        self.win.connect_is_active_notify(move |win| {
            if let Some(w) = x.upgrade().filter(|_| win.is_active()) {
                w.wipe_clipboard();
            }
        });
        let x = Rc::downgrade(self);
        self.win.connect_close_request(move |_| x.upgrade().map_or(glib::Propagation::Proceed, |w| w.close()));
    }

    pub fn say(&self, t: &str) {
        let toast = adw::Toast::builder().title(glib::markup_escape_text(t)).timeout(if t.len() > 60 { 8 } else { 4 }).build();
        self.toasts.add_toast(toast);
    }

    pub fn saved(self: &Rc<Self>, f: &Path) {
        let name = f.file_name().unwrap_or_default().to_string_lossy();
        let toast = adw::Toast::builder().title(glib::markup_escape_text(&format!("Saved: {name}"))).button_label("Show").timeout(8).build();
        let (f, win) = (gio::File::for_path(f), self.win.clone());
        toast.connect_button_clicked(move |_| gtk::FileLauncher::new(Some(&f)).open_containing_folder(Some(&win), gio::Cancellable::NONE, |_| {}));
        self.toasts.add_toast(toast);
    }

    /// Tell how a recording ended while the window is out of sight.
    pub fn notify(&self, r: &Result<PathBuf, String>) {
        let n = match r {
            Ok(f) => {
                let n = gio::Notification::new("Recording saved");
                n.set_body(Some(&format!("{}\nNothing in it is covered.", f.file_name().unwrap_or_default().to_string_lossy())));
                n.add_button_with_target_value("Show in Files", "app.show-file", Some(&f.to_string_lossy().as_ref().to_variant()));
                n
            }
            Err(e) => {
                let n = gio::Notification::new("The recording had a problem");
                n.set_body(Some(e));
                n
            }
        };
        n.set_default_action_and_target_value("app.show-film", None);
        self.app.send_notification(Some("recording"), &n);
    }

    /// No picture and no recording in it.
    pub fn is_free(&self) -> bool {
        self.base.borrow().is_none() && !self.film.recording() && !self.closing.get() && !self.looking.get()
    }

    pub fn on_film(&self) -> bool {
        self.pages.visible_child_name().as_deref() == Some("film")
    }

    pub fn on_screen(&self) -> bool {
        let put_away = self.win.surface().and_downcast::<gdk::Toplevel>().is_some_and(|t| t.state().contains(gdk::ToplevelState::MINIMIZED));
        self.win.is_visible() && !put_away
    }

    fn unsaved(&self) -> bool {
        self.base.borrow().is_some() && self.kept.borrow().as_ref() != Some(&*self.state.borrow())
    }

    pub fn show_film(self: &Rc<Self>) {
        self.pages.set_visible_child_name("film");
        self.film.fresh(self);
        self.refresh();
    }

    pub fn after_film_change(self: &Rc<Self>) {
        self.refresh();
    }

    fn close(self: &Rc<Self>) -> glib::Propagation {
        if self.closing.get() {
            return glib::Propagation::Proceed;
        }
        if self.film.recording() {
            self.film.stop(self);
            self.say("The recording was stopped and is being saved.");
            return glib::Propagation::Stop;
        }
        if self.unsaved() {
            let d = adw::AlertDialog::builder().heading("Throw this picture away?").body("It hasn't been saved or copied like this.").build();
            d.add_responses(&[("no", "Keep it open"), ("save", "Save"), ("yes", "Throw away")]);
            d.set_response_appearance("yes", adw::ResponseAppearance::Destructive);
            d.set_response_enabled("save", !self.looking.get());
            d.set_default_response(Some("no"));
            d.set_close_response("no");
            let x = self.clone();
            d.connect_response(None, move |_, r| match r {
                "yes" => x.leave(),
                "save" => x.save(),
                _ => {}
            });
            d.present(Some(&self.win));
            return glib::Propagation::Stop;
        }
        self.leave();
        glib::Propagation::Stop
    }

    fn leave(self: &Rc<Self>) {
        self.closing.set(true);
        self.stop.borrow().now();
        // Leaving with the desktop's uncovered copy still on the clipboard would be a leak.
        self.wipe_clipboard();
        let x = self.clone();
        self.win.set_visible(false);
        glib::timeout_add_local_once(Duration::from_millis(if self.clean_clipboard.get() { 400 } else { 0 }), move || {
            forget(&x);
            x.type_box.unparent();
            x.win.destroy();
        });
    }

    fn clear(self: &Rc<Self>) {
        self.stop.borrow().now();
        *self.base.borrow_mut() = None;
        self.looking.set(false);
        self.reset();
        self.pages.set_visible_child_name("start");
        self.refresh();
    }

    fn reset(&self) {
        *self.state.borrow_mut() = Work::default();
        self.past.borrow_mut().clear();
        self.future.borrow_mut().clear();
        *self.kept.borrow_mut() = None;
        self.canvas.hover.set(None);
        self.canvas.chosen.set(None);
        self.tool_buttons[0].set_active(true);
    }

    // ---- getting a picture

    pub fn capture(self: &Rc<Self>, wait: u32) {
        let was_there = self.win.is_visible();
        // No window of Shot belongs in the picture: the list beside a picture shows what was
        // covered, in plain text.
        let hidden = super::hide_all();
        let hold = self.app.hold();
        let x = self.clone();
        glib::spawn_future_local(async move {
            let ms = u64::from(wait) * 1000 + if hidden.is_empty() { 0 } else { 350 };
            if ms > 0 {
                glib::timeout_future(Duration::from_millis(ms)).await;
            }
            let asked = SystemTime::now();
            let r = portal::screenshot().await;
            hidden.iter().for_each(|w| w.win.set_visible(true));
            match r {
                Ok(p) => {
                    x.take(p, asked).await;
                    x.win.present();
                }
                Err(e) => {
                    if e != CANCELLED {
                        x.say(&e);
                    }
                    if e != CANCELLED {
                        x.win.present();
                    } else if !was_there {
                        forget(&x);
                        x.type_box.unparent();
                        x.win.destroy();
                    }
                }
            }
            drop(hold);
        });
    }

    async fn take(self: &Rc<Self>, p: PathBuf, asked: SystemTime) {
        let remove = settings().remove_original;
        let q = p.clone();
        let r = gio::spawn_blocking(move || {
            let m = std::fs::metadata(&q).map_err(|e| e.to_string())?;
            let i = open(&q)?;
            // As soon as it's read, so it's gone before a cloud folder can take it along.
            let gone = if remove { keep::remove_original(&q, asked, &m) } else { Ok(()) };
            Ok::<_, String>((i, gone))
        })
        .await
        .unwrap_or_else(|_| Err("The picture couldn't be read.".into()));
        match r {
            Ok((i, gone)) => {
                if remove {
                    let _ = gtk::RecentManager::default().remove_item(&gio::File::for_path(&p).uri());
                    self.clean_clipboard.set(true);
                }
                self.put(i, keep::name("Screenshot"));
                if let Err(e) = gone {
                    self.say(&format!("The uncovered original is still there, {e}: {}", p.display()));
                }
            }
            Err(e) => self.say(&e),
        }
    }

    pub fn open(self: &Rc<Self>, p: &Path) {
        let stem = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let (q, x) = (p.to_path_buf(), self.clone());
        self.looking.set(true);
        work(
            move || open(&q),
            move |r| {
                x.looking.set(false);
                match r.unwrap_or_else(|| Err("The picture couldn't be read.".into())) {
                    Ok(i) => x.put(i, format!("{stem} (covered)")),
                    Err(e) => x.say(&e),
                }
            },
        );
    }

    fn ask_open(self: &Rc<Self>) {
        let f = gtk::FileFilter::new();
        f.set_name(Some("PNG and JPG pictures"));
        f.add_mime_type("image/png");
        f.add_mime_type("image/jpeg");
        let l = gio::ListStore::new::<gtk::FileFilter>();
        l.append(&f);
        let x = self.clone();
        gtk::FileDialog::builder().title("Open a picture").filters(&l).build().open(Some(&self.win), gio::Cancellable::NONE, move |r| {
            if let Some(p) = r.ok().and_then(|f| f.path()) {
                let to = if x.is_free() { x.clone() } else { free_window(&x.app) };
                to.open(&p);
                to.win.present();
            }
        });
    }

    fn put(self: &Rc<Self>, i: RgbaImage, name: String) {
        self.reset();
        *self.name.borrow_mut() = name;
        self.canvas.new_picture(i.width(), i.height());
        self.canvas.show(&texture(&i));
        *self.base.borrow_mut() = Some(Arc::new(i));
        self.pages.set_visible_child_name("picture");
        self.look();
    }

    /// Find what's private. Copy and Save wait for this.
    fn look(self: &Rc<Self>) {
        let Some(base) = self.base.borrow().clone() else { return };
        self.looking.set(true);
        self.refresh();
        let stop = Stop::default();
        *self.stop.borrow_mut() = stop.clone();
        let s = settings();
        let (x, b2, mine): (Weak<Window>, _, _) = (Rc::downgrade(self), base.clone(), stop.clone());
        work(
            move || {
                let (words, seen) = std::thread::scope(|t| {
                    let f = t.spawn(|| if s.faces { faces::faces(&b2) } else { vec![] });
                    let words = read::words(&b2, &s.language, &stop).map(|w| private(&w, &own::words()));
                    (words, f.join().unwrap_or_default())
                });
                (words, seen)
            },
            move |r| {
                let Some(w) = x.upgrade().filter(|_| !mine.wanted()) else { return };
                w.looking.set(false);
                let (words, mut all) = r.unwrap_or_else(|| (Err("Something went wrong inside Shot.".into()), vec![]));
                match words {
                    Ok(t) => all.extend(t),
                    Err(e) => {
                        let d = adw::AlertDialog::builder()
                            .heading("The text couldn't be checked")
                            .body(format!("{e}\n\nPrivate text in this picture is NOT covered. Cover it by hand before you share it."))
                            .build();
                        d.add_response("ok", "I'll look myself");
                        d.present(Some(&w.win));
                    }
                }
                all.sort_by_key(|f: &Found| (f.kind, f.rect.y, f.rect.x));
                // What was found isn't a step to undo; marks made in the meantime stay.
                w.state.borrow_mut().found = all.clone();
                w.past.borrow_mut().iter_mut().for_each(|p| p.found.clone_from(&all));
                w.refresh();
                w.redraw();
            },
        );
    }

    /// GNOME also puts the uncovered picture on the clipboard. Take it off, but only that.
    fn wipe_clipboard(self: &Rc<Self>) {
        let Some(base) = self.base.borrow().clone().filter(|_| self.clean_clipboard.get()) else { return };
        let c = self.win.clipboard();
        if !c.formats().contain_mime_type("image/png") {
            self.clean_clipboard.set(false);
            return;
        }
        let x = self.clone();
        c.clone().read_texture_async(gio::Cancellable::NONE, move |r| {
            let Ok(Some(t)) = r else { return };
            let (w, h) = (t.width() as usize, t.height() as usize);
            if (w as u32, h as u32) != base.dimensions() {
                x.clean_clipboard.set(false);
                return;
            }
            let mut d = gdk::TextureDownloader::new(&t);
            d.set_format(gdk::MemoryFormat::R8g8b8a8);
            let (got, stride) = d.download_bytes();
            let same = (0..h).all(|y| got[y * stride..y * stride + w * 4] == base.as_raw()[y * w * 4..(y + 1) * w * 4]);
            if same {
                let _ = c.set_content(gdk::ContentProvider::NONE);
            }
            x.clean_clipboard.set(false);
        });
    }

    // ---- working on it

    fn edit(self: &Rc<Self>, f: impl FnOnce(&mut Work)) {
        let before = self.state.borrow().clone();
        f(&mut self.state.borrow_mut());
        if *self.state.borrow() != before {
            self.past.borrow_mut().push(before);
            self.future.borrow_mut().clear();
            self.refresh();
            self.redraw();
        }
    }

    fn travel(self: &Rc<Self>, from: &RefCell<Vec<Work>>, to: &RefCell<Vec<Work>>) {
        let Some(s) = from.borrow_mut().pop() else { return };
        to.borrow_mut().push(self.state.replace(s));
        self.refresh();
        self.redraw();
    }

    fn did(self: &Rc<Self>, d: Did) {
        match d {
            Did::Drew(m) => self.edit(|s| s.marks.push(m)),
            Did::Cropped(r) => {
                self.edit(|s| s.crop = Some(r));
                self.tool_buttons[0].set_active(true);
            }
            Did::Point(x, y) => {
                let s = self.state.borrow().clone();
                let k = self.base.borrow().as_ref().map_or(1.0, |b| scale(b.width(), b.height()));
                let mark = s.marks.iter().rposition(|m| {
                    let (l, t, w, h) = bounds(m, k);
                    x >= l && y >= t && x < l + w && y < t + h
                });
                let small = s.found.iter().enumerate().filter(|(_, f)| f.rect.grow(3).has(x, y)).min_by_key(|(_, f)| f.rect.area());
                match (mark, small) {
                    (Some(n), _) => {
                        self.canvas.chosen.set(Some(n));
                        self.canvas.over.queue_draw();
                    }
                    (None, Some((n, _))) => self.edit(|s| s.found[n].on = !s.found[n].on),
                    _ => {
                        self.canvas.chosen.set(None);
                        self.canvas.over.queue_draw();
                    }
                }
            }
            Did::Type(x, y) => {
                self.typing.set(Some((x, y)));
                self.entry.set_text("");
                let (px, py) = self.canvas.on_widget(x, y);
                self.type_box.set_pointing_to(Some(&gdk::Rectangle::new(px as i32, py as i32, 1, 1)));
                self.type_box.popup();
                self.entry.grab_focus();
            }
        }
    }

    fn redraw(self: &Rc<Self>) {
        let Some(base) = self.base.borrow().clone() else { return };
        let n = self.drawn.get() + 1;
        self.drawn.set(n);
        let (s, x) = (self.state.borrow().clone(), Rc::downgrade(self));
        work(
            move || draw(&base, &s, false),
            move |i| {
                if let (Some(w), Some(i)) = (x.upgrade().filter(|w| w.drawn.get() == n), i) {
                    w.canvas.show(&texture(&i));
                }
            },
        );
    }

    fn refresh(self: &Rc<Self>) {
        let s = self.state.borrow().clone();
        let has = self.base.borrow().is_some();
        let page = self.pages.visible_child_name();
        let picture = page.as_deref() == Some("picture");
        self.copy_button.set_visible(picture);
        self.save_button.set_visible(picture);
        self.new_button.set_visible(page.as_deref() != Some("start") && !self.film.recording());
        let ready = has && !self.looking.get();
        for (name, on) in [
            ("copy", ready),
            ("save", ready),
            ("save-as", ready),
            ("undo", !self.past.borrow().is_empty()),
            ("redo", !self.future.borrow().is_empty()),
            ("film", !self.film.recording()),
        ] {
            if let Some(a) = self.actions.lookup_action(name).and_downcast::<gio::SimpleAction>() {
                a.set_enabled(on);
            }
        }
        self.spinner.set_visible(self.looking.get());
        self.spinner.set_spinning(self.looking.get());
        let (all, on) = (s.found.len(), s.covered());
        self.status.set_label(&if self.looking.get() {
            "Looking for private things\u{2026}".to_string()
        } else if all == 0 {
            "Nothing private was found".into()
        } else if on == all {
            format!("{all} private {} covered", if all == 1 { "thing" } else { "things" })
        } else {
            format!("{on} of {all} private things covered")
        });
        self.all_on.set_visible(ready && all > 1);
        self.all_on.set_label(if on == 0 { "Cover all" } else { "Uncover all" });
        self.crop_off.set_visible(s.crop.is_some());
        self.canvas.update(&s);
        self.fill_list(&s);
    }

    fn fill_list(self: &Rc<Self>, s: &Work) {
        self.list.set_visible(!s.found.is_empty());
        // Same things as before: only move the switches, so the keyboard stays where it is.
        let mut n = 0;
        while let Some(r) = self.list.row_at_index(n) {
            let Some(f) = s.found.get(n as usize).filter(|f| r.widget_name() == key(f)) else { break };
            if let Some(r) = r.downcast_ref::<adw::SwitchRow>() {
                r.set_active(f.on);
            }
            n += 1;
        }
        if n as usize == s.found.len() && self.list.row_at_index(n).is_none() {
            return;
        }
        self.list.remove_all();
        for (n, f) in s.found.iter().enumerate() {
            let r = adw::SwitchRow::builder()
                .title(f.kind.label())
                .subtitle(if f.kind == Kind::Face { String::new() } else { glib::markup_escape_text(&f.text).to_string() })
                .subtitle_lines(1)
                .active(f.on)
                .build();
            r.set_widget_name(&key(f));
            let x = Rc::downgrade(self);
            r.connect_active_notify(move |r| {
                if let Some(w) = x.upgrade().filter(|w| w.state.borrow().found.get(n).is_some_and(|f| f.on != r.is_active())) {
                    let on = r.is_active();
                    w.edit(|s| s.found[n].on = on);
                }
            });
            let m = gtk::EventControllerMotion::new();
            let (h, o, rect) = (self.canvas.hover.clone(), self.canvas.over.clone(), f.rect);
            m.connect_enter(move |_, _, _| show(&h, &o, Some(rect)));
            let (h, o) = (self.canvas.hover.clone(), self.canvas.over.clone());
            m.connect_leave(move |_| show(&h, &o, None));
            r.add_controller(m);
            self.list.append(&r);
        }
    }

    // ---- giving it away

    /// The finished picture as a file, made off the window's thread.
    fn finished(self: &Rc<Self>, format: String, then: impl FnOnce(&Rc<Window>, Vec<u8>, Work) + 'static) {
        let Some(base) = self.base.borrow().clone().filter(|_| !self.looking.get()) else { return };
        let (s, s2, x) = (self.state.borrow().clone(), self.state.borrow().clone(), self.clone());
        work(
            move || bytes(&draw(&base, &s, true), &format),
            move |r| match r.unwrap_or_else(|| Err("Something went wrong inside Shot.".into())) {
                Ok(d) => then(&x, d, s2),
                Err(e) => x.say(&e),
            },
        );
    }

    fn copy(self: &Rc<Self>) {
        self.finished("png".into(), |w, d, s| {
            let p = gdk::ContentProvider::for_bytes("image/png", &glib::Bytes::from_owned(d));
            match w.win.clipboard().set_content(Some(&p)) {
                Ok(()) => {
                    w.clean_clipboard.set(false);
                    *w.kept.borrow_mut() = Some(s);
                    w.say("Copied, with the covers");
                }
                Err(_) => w.say("The desktop didn't take the picture. Try Save."),
            }
        });
    }

    fn save(self: &Rc<Self>) {
        let c = settings();
        let format = c.format.clone();
        self.finished(c.format.clone(), move |w, d, s| {
            let r = keep::save(&d, &c.pictures(), &w.name.borrow(), &format);
            match r {
                Ok(p) => {
                    *w.kept.borrow_mut() = Some(s);
                    w.saved(&p);
                }
                Err(e) => w.say(&e),
            }
        });
    }

    fn save_as(self: &Rc<Self>) {
        let c = settings();
        let x = self.clone();
        let d = gtk::FileDialog::builder().title("Save as").initial_name(format!("{}.{}", self.name.borrow(), c.format)).build();
        let _ = std::fs::create_dir_all(c.pictures());
        d.set_initial_folder(Some(&gio::File::for_path(c.pictures())));
        d.save(Some(&self.win), gio::Cancellable::NONE, move |r| {
            let Some(p) = r.ok().and_then(|f| f.path()) else { return };
            let jpg = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
            x.finished(if jpg { "jpg" } else { "png" }.into(), move |w, d, s| match keep::save_as(&d, &p) {
                Ok(()) => {
                    *w.kept.borrow_mut() = Some(s);
                    w.saved(&p);
                }
                Err(e) => w.say(&e),
            });
        });
    }
}

fn key(f: &Found) -> String {
    format!("{}-{}-{}", f.kind.label(), f.rect.x, f.rect.y)
}

fn show(h: &Cell<Option<Rect>>, o: &gtk::DrawingArea, r: Option<Rect>) {
    h.set(r);
    o.queue_draw();
}
