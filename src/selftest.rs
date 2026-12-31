// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `--selftest`: does the important part work on this PC? Needs no screen and no network.

use crate::find::{private, Kind};
use crate::picture::{bytes, draw, Rect, Work};
use crate::run::Stop;
use crate::{faces, read, record, VERSION};
use gtk::cairo;
use image::{Rgba, RgbaImage};

const LINES: [(&str, Option<Kind>); 7] = [
    ("Meeting notes for Tuesday", None),
    ("Write to mia.example@example.com", Some(Kind::Email)),
    ("Server is at 192.168.40.17 now", Some(Kind::Ip)),
    ("Call (919) 555-0142 after lunch", Some(Kind::Phone)),
    ("Password: correct-horse-9", Some(Kind::Secret)),
    ("Adapter 3c:7c:3f:1e:22:9a", Some(Kind::Mac)),
    ("Bring the blue folder", None),
];

pub fn run() -> bool {
    println!("Phosphor Shot {VERSION} self-test");
    let mut ok = true;
    for (what, r) in [
        ("finding and covering text", text()),
        ("looking for faces", face()),
        ("recording WebM", video("webm")),
        ("recording MP4", if record::working_h264().is_some() { video("mp4") } else { Ok("left out: this PC has no H.264 encoder".into()) }),
    ] {
        match r {
            Ok(d) => println!("  ok    {what}{}{d}", if d.is_empty() { "" } else { ": " }),
            Err(e) => {
                ok = false;
                println!("  FAIL  {what}: {e}");
            }
        }
    }
    println!("{}", if ok { "Everything works." } else { "Something doesn't work." });
    ok
}

/// A made-up screen: light on the left, a dark terminal on the right.
pub fn sample() -> Result<RgbaImage, String> {
    let (w, h) = (1100, 330);
    let mut s = cairo::ImageSurface::create(cairo::Format::Rgb24, w, h).map_err(|e| e.to_string())?;
    {
        let c = cairo::Context::new(&s).map_err(|e| e.to_string())?;
        for (x, back, front) in [(0.0, 0.97, 0.12), (550.0, 0.09, 0.88)] {
            c.set_source_rgb(back, back, back);
            c.rectangle(x, 0.0, 550.0, f64::from(h));
            c.fill().map_err(|e| e.to_string())?;
            let l = pangocairo::functions::create_layout(&c);
            l.set_font_description(Some(&gtk::pango::FontDescription::from_string("Sans 11")));
            c.set_source_rgb(front, front, front);
            for (n, (t, _)) in LINES.iter().enumerate() {
                l.set_text(t);
                c.move_to(x + 24.0, 20.0 + 42.0 * n as f64);
                pangocairo::functions::show_layout(&c, &l);
            }
        }
    }
    let stride = s.stride() as usize;
    let d = s.data().map_err(|e| e.to_string())?;
    Ok(RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let at = y as usize * stride + x as usize * 4;
        Rgba([d[at + 2], d[at + 1], d[at], 255])
    }))
}

fn text() -> Result<String, String> {
    let i = sample()?;
    let found = private(&read::words(&i, "eng", &Stop::default())?, &[]);
    for (n, (t, kind)) in LINES.iter().enumerate() {
        for (side, x) in [("light", 0), ("dark", 550)] {
            let row = Rect { x, y: 14 + 42 * n as u32, w: 550, h: 30 };
            let hit = found.iter().find(|f| f.rect.overlap(row) * 2 > f.rect.area());
            if hit.map(|f| f.kind) != *kind {
                return Err(format!("\u{201c}{t}\u{201d} on the {side} side came out as {:?}", hit.map(|f| (f.kind, &f.text))));
            }
        }
    }
    // Read the finished picture again: nothing private may be left in it.
    let work = Work { found, ..Work::default() };
    let done = draw(&i, &work, true);
    let back = image::load_from_memory(&bytes(&done, "png")?).map_err(|e| e.to_string())?.into_rgba8();
    let left = private(&read::words(&back, "eng", &Stop::default())?, &[]);
    if !left.is_empty() {
        return Err(format!("still readable afterwards: {left:?}"));
    }
    Ok(format!("{} of {} covered, none readable afterwards", work.covered(), LINES.iter().filter(|l| l.1.is_some()).count() * 2))
}

/// A drawn face, so no real person's picture is needed.
pub fn drawn_face() -> Result<RgbaImage, String> {
    let (w, h) = (640, 480);
    let mut s = cairo::ImageSurface::create(cairo::Format::Rgb24, w, h).map_err(|e| e.to_string())?;
    portrait(&cairo::Context::new(&s).map_err(|e| e.to_string())?, 320.0, 230.0, 1.0);
    let stride = s.stride() as usize;
    let d = s.data().map_err(|e| e.to_string())?;
    Ok(RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let at = y as usize * stride + x as usize * 4;
        Rgba([d[at + 2], d[at + 1], d[at], 255])
    }))
}

fn face() -> Result<String, String> {
    if !faces::faces(&drawn_face()?).iter().any(|f| f.rect.has(320.0, 230.0)) {
        return Err("the drawn face wasn't found".into());
    }
    Ok(String::new())
}

fn portrait(c: &cairo::Context, x: f64, y: f64, k: f64) {
    let blob = |cx: f64, cy: f64, rx: f64, ry: f64, (r, g, b): (f64, f64, f64)| {
        let _ = c.save();
        c.translate(x + cx * k, y + cy * k);
        c.scale(rx * k, ry * k);
        c.set_source_rgb(r, g, b);
        c.arc(0.0, 0.0, 1.0, 0.0, std::f64::consts::TAU);
        let _ = c.fill();
        let _ = c.restore();
    };
    c.set_source_rgb(0.62, 0.70, 0.76);
    c.rectangle(x - 320.0 * k, y - 230.0 * k, 640.0 * k, 480.0 * k);
    let _ = c.fill();
    let (hair, skin, shade) = ((0.20, 0.13, 0.09), (0.87, 0.69, 0.57), (0.76, 0.56, 0.45));
    blob(0.0, 230.0, 170.0, 90.0, (0.20, 0.32, 0.50));
    blob(0.0, 130.0, 42.0, 60.0, shade);
    blob(0.0, -28.0, 106.0, 128.0, hair);
    blob(-90.0, 8.0, 13.0, 26.0, shade);
    blob(90.0, 8.0, 13.0, 26.0, shade);
    blob(0.0, 8.0, 86.0, 112.0, skin);
    blob(0.0, -92.0, 84.0, 34.0, hair);
    for s in [-1.0, 1.0] {
        blob(s * 36.0, -36.0, 21.0, 5.0, hair);
        blob(s * 36.0, -14.0, 17.0, 9.0, (0.96, 0.95, 0.93));
        blob(s * 36.0, -14.0, 8.0, 8.5, (0.22, 0.15, 0.10));
        blob(s * 36.0, -14.0, 3.5, 3.5, (0.02, 0.02, 0.02));
        blob(s * 36.0, -23.0, 19.0, 3.5, shade);
        blob(s * 9.0, 32.0, 6.0, 4.0, (0.45, 0.28, 0.22));
    }
    blob(0.0, 24.0, 13.0, 12.0, (0.82, 0.62, 0.50));
    blob(0.0, 66.0, 33.0, 10.0, (0.70, 0.33, 0.30));
    blob(0.0, 65.0, 28.0, 2.5, (0.35, 0.13, 0.13));
}

fn video(format: &'static str) -> Result<String, String> {
    let f = std::env::temp_dir().join(format!("phosphor-shot-selftest-{}.{format}", std::process::id()));
    let plan = record::Plan { format, fps: 30, mic: Some(String::new()), pc_sound: true };
    let r = (|| {
        let r = record::Recorder::start(record::Source::Pretend, &plan, &f)?;
        std::thread::sleep(std::time::Duration::from_millis(2500));
        let with = r.encoder.clone();
        r.stop()?;
        if format == "mp4" && gst::ElementFactory::find("avdec_h264").is_none() && gst::ElementFactory::find("openh264dec").is_none() {
            return Ok(with);
        }
        let long = record::plays(&f)?.as_secs_f32();
        if !(1.0..6.0).contains(&long) {
            return Err(format!("2.5 seconds became {long:.1}"));
        }
        Ok(with)
    })();
    let _ = std::fs::remove_file(&f);
    r
}
