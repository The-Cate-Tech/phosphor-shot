// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The picture in the middle, and drawing on it.

use adw::prelude::*;
use gtk::{cairo, gdk};
use phosphor_shot::picture::{scale, sketch, Color, Mark, Rect, Work, COLORS};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Choose,
    Cover,
    Blur,
    Frame,
    Arrow,
    Text,
    Crop,
}

pub enum Did {
    /// Clicked at this point of the picture with the Choose tool
    Point(f64, f64),
    Drew(Mark),
    Cropped(Rect),
    /// Wants to type here
    Type(f64, f64),
}

pub struct Canvas {
    pub widget: gtk::ScrolledWindow,
    pub over: gtk::DrawingArea,
    picture: gtk::Picture,
    size: Rc<Cell<(u32, u32)>>,
    zoom: Cell<Option<f64>>,
    pub tool: Rc<Cell<Tool>>,
    pub color: Rc<Cell<Color>>,
    /// What the overlay needs to know: boxes that are off, the crop, the chosen mark.
    work: Rc<RefCell<Work>>,
    pub chosen: Rc<Cell<Option<usize>>>,
    pub hover: Rc<Cell<Option<Rect>>>,
    drag: Rc<Cell<Option<(Point, Point)>>>,
}

type Point = (f64, f64);

/// Where the picture is inside its widget: left, top, and how much smaller.
fn place(area: (f64, f64), pic: (u32, u32)) -> (f64, f64, f64) {
    let (pw, ph) = (f64::from(pic.0.max(1)), f64::from(pic.1.max(1)));
    let k = (area.0 / pw).min(area.1 / ph);
    ((area.0 - pw * k) / 2.0, (area.1 - ph * k) / 2.0, k)
}

fn mark(t: Tool, a: (f64, f64), b: (f64, f64), (w, h): (u32, u32), c: Color) -> Option<Mark> {
    let r = Rect::between(a, b, w, h);
    let enough = r.w >= 4 && r.h >= 4;
    match t {
        Tool::Cover if enough => Some(Mark::Cover(r)),
        Tool::Blur if enough => Some(Mark::Blur(r)),
        Tool::Frame if enough => Some(Mark::Frame(r, c)),
        Tool::Arrow if r.w + r.h >= 8 => {
            let c1 = |p: (f64, f64)| (p.0.clamp(0.0, f64::from(w)), p.1.clamp(0.0, f64::from(h)));
            Some(Mark::Arrow(c1(a), c1(b), c))
        }
        _ => None,
    }
}

/// The box around a mark, for choosing it.
pub fn bounds(m: &Mark, k: f64) -> (f64, f64, f64, f64) {
    match m {
        Mark::Cover(r) | Mark::Blur(r) | Mark::Frame(r, _) => (f64::from(r.x), f64::from(r.y), f64::from(r.w), f64::from(r.h)),
        Mark::Arrow(a, b, _) => {
            let (x, y) = (a.0.min(b.0) - 8.0 * k, a.1.min(b.1) - 8.0 * k);
            (x, y, a.0.max(b.0) + 8.0 * k - x, a.1.max(b.1) + 8.0 * k - y)
        }
        Mark::Text(at, t, _) => (at.0, at.1, t.chars().count() as f64 * 16.0 * k, 34.0 * k),
    }
}

impl Canvas {
    pub fn new() -> Canvas {
        let picture = gtk::Picture::builder().content_fit(gtk::ContentFit::Contain).can_shrink(true).hexpand(true).vexpand(true).build();
        let over = gtk::DrawingArea::builder().focusable(true).build();
        over.update_property(&[gtk::accessible::Property::Label("The picture. Private things are listed beside it and can be switched there.")]);
        let both = gtk::Overlay::builder().child(&picture).build();
        both.add_overlay(&over);
        let widget = gtk::ScrolledWindow::builder().child(&both).hexpand(true).vexpand(true).build();
        widget.add_css_class("canvas");
        let c = Canvas {
            widget,
            over,
            picture,
            size: Rc::new(Cell::new((1, 1))),
            zoom: Cell::new(None),
            tool: Rc::new(Cell::new(Tool::Choose)),
            color: Rc::new(Cell::new(COLORS[0].1)),
            work: Rc::default(),
            chosen: Rc::default(),
            hover: Rc::default(),
            drag: Rc::default(),
        };
        c.paint();
        c
    }

    fn paint(&self) {
        let (size, work, chosen, hover, drag, tool, color) =
            (self.size.clone(), self.work.clone(), self.chosen.clone(), self.hover.clone(), self.drag.clone(), self.tool.clone(), self.color.clone());
        self.over.set_draw_func(move |_, c, w, h| {
            let (l, t, k) = place((f64::from(w), f64::from(h)), size.get());
            let _ = c.save();
            c.translate(l, t);
            c.scale(k, k);
            let px = 1.0 / k;
            let outline = |c: &cairo::Context, (x, y, w, h): (f64, f64, f64, f64), dash: bool| {
                c.set_line_width(3.5 * px);
                c.set_source_rgba(0.0, 0.0, 0.0, 0.6);
                c.rectangle(x, y, w, h);
                let _ = c.stroke_preserve();
                if dash {
                    c.set_dash(&[6.0 * px, 4.0 * px], 0.0);
                }
                c.set_line_width(1.6 * px);
                c.set_source_rgb(0.29, 0.87, 0.50);
                let _ = c.stroke();
                c.set_dash(&[], 0.0);
            };
            let frame = |r: Rect| (f64::from(r.x), f64::from(r.y), f64::from(r.w), f64::from(r.h));
            let work = work.borrow();
            for f in work.found.iter().filter(|f| !f.on) {
                outline(c, frame(f.rect.grow(3)), true);
            }
            if let Some(m) = chosen.get().and_then(|n| work.marks.get(n)) {
                outline(c, bounds(m, scale(size.get().0, size.get().1)), true);
            }
            if let Some(r) = hover.get() {
                outline(c, frame(r.grow(6)), false);
            }
            let dragging = drag.get();
            let crop = match (tool.get(), dragging) {
                (Tool::Crop, Some((a, b))) => Some(Rect::between(a, b, size.get().0, size.get().1)),
                _ => work.crop,
            };
            if let Some(r) = crop {
                // Darken what goes away.
                c.set_source_rgba(0.0, 0.0, 0.0, 0.62);
                c.set_fill_rule(cairo::FillRule::EvenOdd);
                c.rectangle(0.0, 0.0, f64::from(size.get().0), f64::from(size.get().1));
                let (x, y, w, h) = frame(r);
                c.rectangle(x, y, w, h);
                let _ = c.fill();
                outline(c, (x, y, w, h), false);
            }
            if let Some(m) = dragging.and_then(|(a, b)| mark(tool.get(), a, b, size.get(), color.get())) {
                sketch(c, &m, scale(size.get().0, size.get().1));
            }
            let _ = c.restore();
        });
    }

    pub fn wire(&self, did: impl Fn(Did) + 'static) {
        let did = Rc::new(did);
        let g = gtk::GestureDrag::new();
        let (size, over, drag, tool) = (self.size.clone(), self.over.clone(), self.drag.clone(), self.tool.clone());
        let point = {
            let (size, over) = (size.clone(), over.clone());
            move |x: f64, y: f64| {
                let (l, t, k) = place((f64::from(over.width()), f64::from(over.height())), size.get());
                ((x - l) / k, (y - t) / k)
            }
        };
        let (p, d, o) = (point.clone(), drag.clone(), over.clone());
        g.connect_drag_begin(move |_, x, y| {
            o.grab_focus();
            d.set(Some((p(x, y), p(x, y))));
        });
        let (p, d, o) = (point.clone(), drag.clone(), over.clone());
        g.connect_drag_update(move |g, dx, dy| {
            if let (Some((a, _)), Some((x, y))) = (d.get(), g.start_point()) {
                d.set(Some((a, p(x + dx, y + dy))));
                o.queue_draw();
            }
        });
        let (color, o) = (self.color.clone(), over.clone());
        g.connect_drag_end(move |_, _, _| {
            let Some((a, b)) = drag.take() else { return };
            o.queue_draw();
            match tool.get() {
                Tool::Choose => did(Did::Point(b.0, b.1)),
                Tool::Text => did(Did::Type(b.0, b.1)),
                Tool::Crop => {
                    let r = Rect::between(a, b, size.get().0, size.get().1);
                    if r.w >= 8 && r.h >= 8 {
                        did(Did::Cropped(r));
                    }
                }
                t => {
                    if let Some(m) = mark(t, a, b, size.get(), color.get()) {
                        did(Did::Drew(m));
                    }
                }
            }
        });
        self.over.add_controller(g);
    }

    /// A point of the picture, in the widget's own pixels.
    pub fn on_widget(&self, x: f64, y: f64) -> (f64, f64) {
        let (l, t, k) = place((f64::from(self.over.width()), f64::from(self.over.height())), self.size.get());
        (l + x * k, t + y * k)
    }

    pub fn show(&self, t: &gdk::Texture) {
        self.picture.set_paintable(Some(t));
    }

    pub fn new_picture(&self, w: u32, h: u32) {
        self.size.set((w, h));
        self.set_zoom(None);
    }

    pub fn update(&self, w: &Work) {
        *self.work.borrow_mut() = w.clone();
        if self.chosen.get().is_some_and(|n| n >= w.marks.len()) {
            self.chosen.set(None);
        }
        self.over.queue_draw();
    }

    pub fn use_tool(&self, t: Tool) {
        self.tool.set(t);
        self.chosen.set(None);
        self.over.set_cursor_from_name(Some(match t {
            Tool::Choose => "default",
            Tool::Text => "text",
            _ => "crosshair",
        }));
        self.over.queue_draw();
    }

    /// None fits it to the window.
    pub fn set_zoom(&self, z: Option<f64>) {
        self.zoom.set(z);
        let (w, h) = self.size.get();
        match z {
            Some(z) => self.over.set_size_request((f64::from(w) * z) as i32, (f64::from(h) * z) as i32),
            None => self.over.set_size_request(-1, -1),
        }
        // The overlay asks for its size; the picture below follows.
        self.picture.set_size_request(self.over.width_request(), self.over.height_request());
    }

    pub fn step_zoom(&self, by: f64) {
        let now = self.zoom.get().unwrap_or_else(|| place((f64::from(self.over.width()), f64::from(self.over.height())), self.size.get()).2);
        self.set_zoom(Some((now * by).clamp(0.05, 6.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_slips_draw_nothing() {
        let c = COLORS[0].1;
        assert_eq!(mark(Tool::Cover, (5.0, 5.0), (7.0, 60.0), (100, 100), c), None);
        assert_eq!(mark(Tool::Cover, (90.0, 90.0), (300.0, 20.0), (100, 100), c), Some(Mark::Cover(Rect { x: 90, y: 20, w: 10, h: 70 })));
        assert_eq!(place((200.0, 100.0), (50, 50)), (50.0, 0.0, 2.0));
    }
}
