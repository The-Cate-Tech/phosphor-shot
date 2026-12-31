// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! A picture, and what is put on it. The window shows exactly what `draw` gives, so what's
//! on the screen is what gets saved.

use crate::find::Found;
use gtk::{cairo, pango};
use image::{Rgba, RgbaImage};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn area(self) -> u64 {
        u64::from(self.w) * u64::from(self.h)
    }
    /// The smallest box around both.
    pub fn with(self, o: Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect { x, y, w: (self.x + self.w).max(o.x + o.w) - x, h: (self.y + self.h).max(o.y + o.h) - y }
    }
    pub fn overlap(self, o: Rect) -> u64 {
        let w = (self.x + self.w).min(o.x + o.w).saturating_sub(self.x.max(o.x));
        let h = (self.y + self.h).min(o.y + o.h).saturating_sub(self.y.max(o.y));
        u64::from(w) * u64::from(h)
    }
    pub fn grow(self, by: u32) -> Rect {
        let (x, y) = (self.x.saturating_sub(by), self.y.saturating_sub(by));
        Rect { x, y, w: self.x + self.w + by - x, h: self.y + self.h + by - y }
    }
    pub fn inside(self, w: u32, h: u32) -> Rect {
        let (x, y) = (self.x.min(w), self.y.min(h));
        Rect { x, y, w: self.w.min(w - x), h: self.h.min(h - y) }
    }
    pub fn has(self, x: f64, y: f64) -> bool {
        x >= f64::from(self.x) && y >= f64::from(self.y) && x < f64::from(self.x + self.w) && y < f64::from(self.y + self.h)
    }
    /// From two corners, in any order, to whole pixels outwards.
    pub fn between(a: (f64, f64), b: (f64, f64), w: u32, h: u32) -> Rect {
        let clamp = |v: f64, m: u32| v.clamp(0.0, f64::from(m));
        let (l, r) = (clamp(a.0.min(b.0), w).floor(), clamp(a.0.max(b.0), w).ceil());
        let (t, u) = (clamp(a.1.min(b.1), h).floor(), clamp(a.1.max(b.1), h).ceil());
        Rect { x: l as u32, y: t as u32, w: (r - l) as u32, h: (u - t) as u32 }
    }
}

pub type Color = (f64, f64, f64);
pub const COLORS: [(&str, Color); 6] = [
    ("Red", (0.93, 0.20, 0.20)),
    ("Orange", (0.97, 0.55, 0.10)),
    ("Green", (0.10, 0.72, 0.36)),
    ("Blue", (0.16, 0.47, 0.96)),
    ("Black", (0.0, 0.0, 0.0)),
    ("White", (1.0, 1.0, 1.0)),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Solid black. The pixels under it are gone.
    Cover(Rect),
    Blur(Rect),
    Frame(Rect, Color),
    Arrow((f64, f64), (f64, f64), Color),
    Text((f64, f64), String, Color),
}

/// Everything that can be undone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Work {
    pub found: Vec<Found>,
    pub marks: Vec<Mark>,
    pub crop: Option<Rect>,
}

impl Work {
    pub fn covered(&self) -> usize {
        self.found.iter().filter(|f| f.on).count()
    }
}

/// Line width and letter size that suit the picture.
pub fn scale(w: u32, h: u32) -> f64 {
    (f64::from(w.max(h)) / 1600.0).clamp(0.8, 3.0)
}

/// The finished picture. `keep_crop` false shows the whole one, for choosing the crop.
pub fn draw(base: &RgbaImage, work: &Work, keep_crop: bool) -> RgbaImage {
    let mut i = base.clone();
    let (w, h) = i.dimensions();
    for m in &work.marks {
        if let Mark::Blur(r) = m {
            blur(&mut i, r.inside(w, h));
        }
    }
    // Covers last, so no blur can carry a covered pixel out from under its box.
    for r in work.found.iter().filter(|f| f.on).map(|f| f.rect.grow(3)) {
        cover(&mut i, r.inside(w, h));
    }
    for m in &work.marks {
        if let Mark::Cover(r) = m {
            cover(&mut i, r.inside(w, h));
        }
    }
    if work.marks.iter().any(|m| !matches!(m, Mark::Cover(_) | Mark::Blur(_))) {
        decorate(&mut i, &work.marks);
    }
    match work.crop.filter(|_| keep_crop).map(|c| c.inside(w, h)).filter(|c| c.w > 0 && c.h > 0) {
        Some(c) => image::imageops::crop_imm(&i, c.x, c.y, c.w, c.h).to_image(),
        None => i,
    }
}

fn cover(i: &mut RgbaImage, r: Rect) {
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            i.put_pixel(x, y, Rgba([0, 0, 0, 255]));
        }
    }
}

/// Averages in coarse squares, then softens the edges between them.
fn blur(i: &mut RgbaImage, r: Rect) {
    if r.w == 0 || r.h == 0 {
        return;
    }
    let side = (r.w.min(r.h) / 3).clamp(14, 90);
    let small = image::imageops::thumbnail(&image::imageops::crop_imm(i, r.x, r.y, r.w, r.h).to_image(), r.w.div_ceil(side), r.h.div_ceil(side));
    let soft = image::imageops::resize(&small, r.w, r.h, image::imageops::FilterType::Triangle);
    image::imageops::replace(i, &soft, i64::from(r.x), i64::from(r.y));
}

fn decorate(i: &mut RgbaImage, marks: &[Mark]) {
    let (w, h) = i.dimensions();
    let Ok(mut s) = cairo::ImageSurface::create(cairo::Format::ARgb32, w as i32, h as i32) else { return };
    {
        let Ok(c) = cairo::Context::new(&s) else { return };
        let k = scale(w, h);
        for m in marks {
            sketch(&c, m, k);
        }
    }
    s.flush();
    let stride = s.stride() as usize;
    let Ok(d) = s.data() else { return };
    for (x, y, p) in i.enumerate_pixels_mut() {
        let at = y as usize * stride + x as usize * 4;
        let [b, g, r, a] = [d[at], d[at + 1], d[at + 2], d[at + 3]].map(u32::from);
        if a > 0 {
            // Cairo's colors are already multiplied by their own opacity.
            let mix = |top: u32, under: u8| (top + u32::from(under) * (255 - a) / 255).min(255) as u8;
            p.0 = [mix(r, p.0[0]), mix(g, p.0[1]), mix(b, p.0[2]), mix(a, p.0[3])];
        }
    }
}

/// A light or dark edge, so a mark shows on any ground.
fn edge(c: &cairo::Context, (r, g, b): Color) {
    if r * 0.3 + g * 0.6 + b * 0.1 > 0.75 {
        c.set_source_rgba(0.0, 0.0, 0.0, 0.55);
    } else {
        c.set_source_rgba(1.0, 1.0, 1.0, 0.8);
    }
}

/// Also used while a mark is still being dragged.
pub fn sketch(c: &cairo::Context, m: &Mark, k: f64) {
    let paint = |c: &cairo::Context, (r, g, b): Color| c.set_source_rgb(r, g, b);
    match m {
        Mark::Cover(r) | Mark::Blur(r) => {
            if matches!(m, Mark::Cover(_)) {
                c.set_source_rgb(0.0, 0.0, 0.0);
            } else {
                c.set_source_rgba(0.5, 0.5, 0.5, 0.7);
            }
            c.rectangle(f64::from(r.x), f64::from(r.y), f64::from(r.w), f64::from(r.h));
            let _ = c.fill();
        }
        Mark::Frame(r, col) => {
            c.set_line_join(cairo::LineJoin::Round);
            for (wide, inner) in [(6.5, false), (4.0, true)] {
                if inner {
                    paint(c, *col);
                } else {
                    edge(c, *col);
                }
                c.set_line_width(wide * k);
                c.rectangle(f64::from(r.x), f64::from(r.y), f64::from(r.w), f64::from(r.h));
                let _ = c.stroke();
            }
        }
        Mark::Arrow(a, b, col) => {
            let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt().max(1.0);
            let (ux, uy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let head = (22.0 * k).min(len * 0.6);
            let wide = head * 0.45;
            let thick = 2.6 * k;
            let neck = (b.0 - ux * head * 0.85, b.1 - uy * head * 0.85);
            c.set_line_join(cairo::LineJoin::Round);
            c.new_path();
            c.move_to(a.0 - uy * thick * 0.6, a.1 + ux * thick * 0.6);
            c.line_to(neck.0 - uy * thick, neck.1 + ux * thick);
            c.line_to(b.0 - ux * head - uy * wide, b.1 - uy * head + ux * wide);
            c.line_to(b.0, b.1);
            c.line_to(b.0 - ux * head + uy * wide, b.1 - uy * head - ux * wide);
            c.line_to(neck.0 + uy * thick, neck.1 - ux * thick);
            c.line_to(a.0 + uy * thick * 0.6, a.1 - ux * thick * 0.6);
            c.close_path();
            edge(c, *col);
            c.set_line_width(2.5 * k);
            let _ = c.stroke_preserve();
            paint(c, *col);
            let _ = c.fill();
        }
        Mark::Text(at, t, col) => {
            let l = letters(c, t, k);
            c.move_to(at.0, at.1);
            pangocairo::functions::layout_path(c, &l);
            c.set_line_join(cairo::LineJoin::Round);
            edge(c, *col);
            c.set_line_width(2.4 * k);
            let _ = c.stroke_preserve();
            paint(c, *col);
            let _ = c.fill();
        }
    }
}

fn letters(c: &cairo::Context, t: &str, k: f64) -> pango::Layout {
    let l = pangocairo::functions::create_layout(c);
    let mut f = pango::FontDescription::from_string("Inter, Noto Sans, Cantarell, Sans");
    f.set_weight(pango::Weight::Bold);
    f.set_absolute_size(30.0 * k * f64::from(pango::SCALE));
    l.set_font_description(Some(&f));
    l.set_text(t);
    l
}

/// Read a PNG or JPG, turned the way its camera meant it.
pub fn open(p: &Path) -> Result<RgbaImage, String> {
    use image::ImageDecoder;
    let bad = |e: String| format!("{} can't be opened: {e}", p.file_name().unwrap_or(p.as_os_str()).to_string_lossy());
    let r = image::ImageReader::open(p).map_err(|e| bad(e.to_string()))?.with_guessed_format().map_err(|e| bad(e.to_string()))?;
    let mut d = r.into_decoder().map_err(|_| bad("Shot reads PNG and JPG pictures".into()))?;
    let (w, h) = d.dimensions();
    if u64::from(w) * u64::from(h) > 120_000_000 {
        return Err(bad("it's too big".into()));
    }
    let turn = d.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut i = image::DynamicImage::from_decoder(d).map_err(|e| bad(e.to_string()))?;
    i.apply_orientation(turn);
    Ok(i.into_rgba8())
}

/// Only pixels: no date, no place, no program name, no camera.
pub fn bytes(i: &RgbaImage, format: &str) -> Result<Vec<u8>, String> {
    use image::ImageEncoder;
    let mut out = std::io::Cursor::new(vec![]);
    let (w, h) = i.dimensions();
    let clear = i.pixels().any(|p| p.0[3] < 255);
    let r = if format == "jpg" || !clear {
        let flat: Vec<u8> = i
            .pixels()
            .flat_map(|p| {
                let a = u32::from(p.0[3]);
                [p.0[0], p.0[1], p.0[2]].map(|v| ((u32::from(v) * a + 255 * (255 - a)) / 255) as u8)
            })
            .collect();
        if format == "jpg" {
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).write_image(&flat, w, h, image::ExtendedColorType::Rgb8)
        } else {
            image::codecs::png::PngEncoder::new(&mut out).write_image(&flat, w, h, image::ExtendedColorType::Rgb8)
        }
    } else {
        image::codecs::png::PngEncoder::new(&mut out).write_image(i.as_raw(), w, h, image::ExtendedColorType::Rgba8)
    };
    r.map_err(|e| format!("The picture couldn't be written: {e}"))?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find::Kind;

    fn noisy() -> RgbaImage {
        RgbaImage::from_fn(200, 120, |x, y| Rgba([(x * 7 % 251) as u8, (y * 13 % 251) as u8, ((x + y) * 5 % 251) as u8, 255]))
    }

    #[test]
    fn nothing_of_a_covered_pixel_survives() {
        // Two pictures that differ only under the boxes must come out the same, byte for byte.
        let a = noisy();
        let mut b = a.clone();
        for y in 50..70 {
            for x in 40..100 {
                b.put_pixel(x, y, Rgba([9, 200, 77, 255]));
            }
        }
        let r = Rect { x: 40, y: 50, w: 60, h: 20 };
        for work in [
            Work { found: vec![Found { kind: Kind::Ip, text: "x".into(), rect: r, on: true }], ..Work::default() },
            Work { marks: vec![Mark::Cover(r), Mark::Text((45.0, 52.0), "hi".into(), COLORS[0].1)], ..Work::default() },
        ] {
            assert_eq!(bytes(&draw(&a, &work, true), "png").unwrap(), bytes(&draw(&b, &work, true), "png").unwrap());
            assert_ne!(draw(&a, &work, true), a);
        }
        let off = Work { found: vec![Found { kind: Kind::Ip, text: "x".into(), rect: r, on: false }], ..Work::default() };
        assert_eq!(draw(&a, &off, true), a);
    }

    #[test]
    fn saved_files_hold_pixels_and_nothing_else() {
        let png = bytes(&noisy(), "png").unwrap();
        let mut at = 8;
        let mut names = vec![];
        while at < png.len() {
            let n = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            names.push(String::from_utf8_lossy(&png[at + 4..at + 8]).into_owned());
            at += n + 12;
        }
        names.dedup();
        assert_eq!(names, ["IHDR", "IDAT", "IEND"]);
        let jpg = bytes(&noisy(), "jpg").unwrap();
        assert!(!jpg.windows(4).any(|w| w == b"Exif") && !jpg.windows(2).any(|w| w == [0xff, 0xfe] || w == [0xff, 0xe1]));
    }

    #[test]
    fn crop_and_marks_at_the_edge() {
        let w = Work {
            marks: vec![
                Mark::Cover(Rect { x: 190, y: 110, w: 900, h: 900 }),
                Mark::Blur(Rect { x: 0, y: 0, w: 50, h: 40 }),
                Mark::Arrow((1.0, 1.0), (1.0, 1.0), COLORS[1].1),
            ],
            crop: Some(Rect { x: 150, y: 100, w: 500, h: 500 }),
            ..Work::default()
        };
        let i = draw(&noisy(), &w, true);
        assert_eq!(i.dimensions(), (50, 20));
        assert_eq!(i.get_pixel(49, 19).0, [0, 0, 0, 255]);
        assert_eq!(draw(&noisy(), &w, false).dimensions(), (200, 120));
        assert_eq!(Rect::between((10.6, 5.0), (2.2, -4.0), 8, 8), Rect { x: 2, y: 0, w: 6, h: 5 });
    }
}
