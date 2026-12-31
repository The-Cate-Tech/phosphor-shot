// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Reading the text in a picture with Tesseract, a separate program that works offline.
//! The picture goes to it through a private folder in memory, never a disk.

use crate::picture::Rect;
use crate::run::{program, run, Stop};
use image::{GrayImage, RgbaImage};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub line: u32,
    pub rect: Rect,
    pub sure: f32,
}

/// Screen text is about 10 pixels high; Tesseract wants 30.
const TALLER: f32 = 2.5;
/// In tiles: Tesseract loses half the words when a terminal and a letter are side by side,
/// and a big screen uses every processor this way. They overlap by more than a long address.
const TILE: (u32, u32) = (1000, 640);
const OVERLAP: (u32, u32) = (320, 72);

fn steps(size: u32, tile: u32, overlap: u32) -> Vec<u32> {
    let mut v = vec![0];
    while v[v.len() - 1] + tile < size {
        v.push(v[v.len() - 1] + tile - overlap);
    }
    v
}

/// A folder only this user can read, gone again when it's dropped.
struct Private(PathBuf);
impl Private {
    fn new() -> Result<Private, String> {
        use std::os::unix::fs::DirBuilderExt;
        let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_dir()).unwrap_or_else(|| "/dev/shm".into());
        for n in 0..1000 {
            let d = base.join(format!("phosphor-shot-{}-{n}", std::process::id()));
            match std::fs::DirBuilder::new().mode(0o700).create(&d) {
                Ok(()) => return Ok(Private(d)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(format!("There's no private place for the picture: {e}")),
            }
        }
        Err("There's no private place for the picture.".into())
    }
}
impl Drop for Private {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn gray(i: &RgbaImage) -> GrayImage {
    GrayImage::from_fn(i.width(), i.height(), |x, y| {
        let [r, g, b, a] = i.get_pixel(x, y).0;
        let v = (u32::from(r) * 77 + u32::from(g) * 151 + u32::from(b) * 28) >> 8;
        // See-through corners of a window count as white.
        image::Luma([((v * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8])
    })
}

/// Dark text on a light ground, block by block: a dark terminal beside a white page.
fn even_out(g: &mut GrayImage) {
    const B: u32 = 32;
    let (w, h) = g.dimensions();
    let (bw, bh) = (w.div_ceil(B), h.div_ceil(B));
    let mut dark = vec![false; (bw * bh) as usize];
    for by in 0..bh {
        for bx in 0..bw {
            let mut v: Vec<u8> = vec![];
            for y in (by * B..((by + 1) * B).min(h)).step_by(2) {
                for x in (bx * B..((bx + 1) * B).min(w)).step_by(2) {
                    v.push(g.get_pixel(x, y).0[0]);
                }
            }
            v.sort_unstable();
            dark[(by * bw + bx) as usize] = v[v.len() / 2] < 128;
        }
    }
    for (x, y, p) in g.enumerate_pixels_mut() {
        if dark[((y / B) * bw + x / B) as usize] {
            p.0[0] = 255 - p.0[0];
        }
    }
}

/// Every word in the picture, in its own pixels.
pub fn words(i: &RgbaImage, language: &str, stop: &Stop) -> Result<Vec<Word>, String> {
    let dir = Private::new()?;
    let plain = gray(i);
    let mut evened = plain.clone();
    even_out(&mut evened);
    // Two looks at the same picture. What one misreads, the other often gets, and an extra
    // box is one click to take off again.
    let looks = if evened == plain { vec![plain] } else { vec![plain, evened] };
    let mut jobs = vec![];
    for g in &looks {
        for top in steps(g.height(), TILE.1, OVERLAP.1) {
            for left in steps(g.width(), TILE.0, OVERLAP.0) {
                jobs.push((g, Rect { x: left, y: top, w: TILE.0.min(g.width() - left), h: TILE.1.min(g.height() - top) }));
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 12).min(jobs.len());
    type Part = Result<Vec<(usize, Vec<Word>)>, String>;
    let parts: Vec<Part> = std::thread::scope(|s| {
        let all: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut out = vec![];
                    loop {
                        let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(g, part)) = jobs.get(n) else { return Ok(out) };
                        out.push((n, tile(g, part, &dir.0.join(format!("{n}.png")), language, stop)?));
                    }
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("Reading the text failed inside Shot.".into()))).collect()
    });
    let mut all = vec![];
    for p in parts {
        all.extend(p?);
    }
    all.sort_by_key(|p| p.0);
    let mut out: Vec<Word> = vec![];
    let mut base = 0;
    for (_, ws) in all {
        let most = ws.iter().map(|w| w.line).max().unwrap_or(0);
        out.extend(ws.into_iter().map(|w| Word { line: w.line + base, ..w }));
        base += most + 1;
    }
    Ok(out)
}

fn tile(g: &GrayImage, r: Rect, file: &std::path::Path, language: &str, stop: &Stop) -> Result<Vec<Word>, String> {
    let part = image::imageops::crop_imm(g, r.x, r.y, r.w, r.h).to_image();
    let (w2, h2) = ((r.w as f32 * TALLER) as u32, (r.h as f32 * TALLER) as u32);
    let big = image::imageops::resize(&part, w2.max(1), h2.max(1), image::imageops::FilterType::CatmullRom);
    big.save(file).map_err(|e| format!("The picture couldn't be passed to Tesseract: {e}"))?;
    let mut c = program("tesseract");
    // 11: find text wherever it is. A screen isn't a page.
    c.arg(file).arg("-").args(["--dpi", "240", "--psm", "11", "-l", language, "tsv"]).env("OMP_THREAD_LIMIT", "1");
    let d = run(c, Duration::from_secs(90), stop, |_| {});
    let _ = std::fs::remove_file(file);
    let d = d?;
    if d.stopped {
        return Err("Stopped.".into());
    }
    if d.timed_out {
        return Err("Reading the text took too long.".into());
    }
    if !d.ok() {
        return Err(if d.err.contains("Failed loading language") {
            format!("Tesseract doesn't have \u{201c}{language}\u{201d} installed. In a terminal: sudo dnf install tesseract-langpack-{language}")
        } else {
            format!("Tesseract couldn't read the picture: {}", d.last_words())
        });
    }
    Ok(parse(&d.out, TALLER, (r.x, r.y)))
}

fn parse(tsv: &str, taller: f32, at: (u32, u32)) -> Vec<Word> {
    let mut out = vec![];
    let mut line = 0;
    for l in tsv.lines() {
        let c: Vec<&str> = l.splitn(12, '\t').collect();
        match c[0] {
            "4" => line += 1,
            "5" if c.len() == 12 && !c[11].trim().is_empty() => {
                let n = |i: usize| c[i].parse::<f32>().unwrap_or(0.0) / taller;
                let (x, y, w, h) = (n(6), n(7), n(8), n(9));
                let rect = Rect { x: x as u32 + at.0, y: y as u32 + at.1, w: w.ceil() as u32 + 1, h: h.ceil() as u32 + 1 };
                out.push(Word { text: c[11].trim().into(), line, rect, sure: c[10].parse().unwrap_or(0.0) });
            }
            _ => {}
        }
    }
    out
}

/// The languages that are installed, as Tesseract's codes.
pub fn languages() -> Vec<String> {
    let mut c = program("tesseract");
    c.arg("--list-langs");
    let Ok(d) = crate::run::ask(c, 10) else { return vec![] };
    // Older versions print the list as if it were an error.
    let all = if d.out.lines().count() > 1 { d.out } else { d.err };
    all.lines().skip(1).map(str::trim).filter(|l| !l.is_empty() && !["osd", "equ"].contains(l)).map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_words_where_they_were() {
        let t = "level\tpage_num\n4\t1\t1\t1\t1\t0\t0\t0\t9\t9\t-1\t\n5\t1\t1\t1\t1\t1\t100\t50\t200\t40\t96\tHello\n5\t1\t1\t1\t1\t2\t320\t50\t20\t40\t96\t \n4\t1\t1\t1\t2\t0\t0\t0\t9\t9\t-1\t\n5\t1\t1\t1\t2\t1\t0\t100\t50\t40\t90\tyou\n";
        let w = parse(t, 2.0, (0, 100));
        assert_eq!(w.len(), 2);
        assert_eq!((w[0].rect, w[0].line, w[1].line), (Rect { x: 50, y: 125, w: 101, h: 21 }, 1, 2));
    }

    #[test]
    fn dark_and_light_both_end_up_light() {
        let mut g = GrayImage::from_fn(128, 32, |x, _| image::Luma([if x < 64 { 20 } else { 240 }]));
        even_out(&mut g);
        assert!(g.pixels().all(|p| p.0[0] > 200));
    }
}
