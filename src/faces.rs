// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Where faces are. Finds that there is a face, never whose. The detector and its model are
//! libfacedetection (BSD-3-Clause), carried in crates/libfacedetection.

use crate::find::{add, Found, Kind};
use crate::picture::Rect;
use image::{imageops, RgbImage, RgbaImage};
use libfacedetection_rs::Detector;

/// Better to cover a doorknob than to miss a face.
const SURE: f32 = 0.45;
/// Tiles of this size keep the memory small on a 4K screen.
const TILE: u32 = 1280;
const OVERLAP: u32 = 256;

pub fn faces(i: &RgbaImage) -> Vec<Found> {
    // The model was made for blue, green, red.
    let bgr = RgbImage::from_fn(i.width(), i.height(), |x, y| {
        let [r, g, b, _] = i.get_pixel(x, y).0;
        image::Rgb([b, g, r])
    });
    let mut d = Detector::new();
    let mut all = vec![];
    // Everything at once, made small, for faces bigger than a tile; then the tiles.
    let longest = i.width().max(i.height());
    if longest > TILE {
        let k = TILE as f32 / longest as f32;
        let (w, h) = (((i.width() as f32 * k) as u32).max(1), ((i.height() as f32 * k) as u32).max(1));
        look(&mut d, &imageops::resize(&bgr, w, h, imageops::FilterType::Triangle), 0, 0, 1.0 / k, i, &mut all);
    }
    for y in steps(i.height()) {
        for x in steps(i.width()) {
            let t = imageops::crop_imm(&bgr, x, y, TILE.min(i.width() - x), TILE.min(i.height() - y)).to_image();
            look(&mut d, &t, x, y, 1.0, i, &mut all);
        }
    }
    all
}

fn steps(size: u32) -> Vec<u32> {
    let mut v = vec![0];
    while v[v.len() - 1] + TILE < size {
        v.push(v[v.len() - 1] + TILE - OVERLAP);
    }
    v
}

fn look(d: &mut Detector, t: &RgbImage, dx: u32, dy: u32, k: f32, whole: &RgbaImage, all: &mut Vec<Found>) {
    let (w, h) = (t.width() as usize, t.height() as usize);
    let Ok(r) = d.detect_bgr(t.as_raw(), w, h, w * 3) else { return };
    for f in r.faces().iter().filter(|f| f.score >= SURE && f.width >= 8.0 && f.height >= 8.0) {
        // Hair, ears and chin give people away too.
        let (mx, my) = (f.width * 0.18, f.height * 0.18);
        let left = ((f.x - mx) * k + dx as f32).max(0.0);
        let top = ((f.y - my * 1.4) * k + dy as f32).max(0.0);
        let right = ((f.x + f.width + mx) * k + dx as f32).min(whole.width() as f32);
        let bottom = ((f.y + f.height + my) * k + dy as f32).min(whole.height() as f32);
        if right - left >= 4.0 && bottom - top >= 4.0 {
            let rect = Rect { x: left as u32, y: top as u32, w: (right - left).ceil() as u32, h: (bottom - top).ceil() as u32 };
            add(all, Found { kind: Kind::Face, text: String::new(), rect, on: true });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_reach_the_edge() {
        assert_eq!(steps(800), [0]);
        assert_eq!(steps(1280), [0]);
        let s = steps(3840);
        assert!(s[s.len() - 1] + TILE >= 3840 && s.windows(2).all(|w| w[1] - w[0] == TILE - OVERLAP));
    }

    #[test]
    fn nobody_on_an_empty_screen() {
        assert!(faces(&RgbaImage::from_pixel(1500, 300, image::Rgba([240, 240, 240, 255]))).is_empty());
    }
}
