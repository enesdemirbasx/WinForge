//! Background removal: colour key, corner flood fill or a single seed point, with tolerance and edge feathering.
use image::{Rgba, RgbaImage};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Flood fill from the corners that share the majority corner colour, staying within `tolerance` of it.
    Corners,
    /// Flood fill from one pixel of the image.
    Seed { x: u32, y: u32 },
    /// Remove every pixel close to this colour anywhere in the image (not just the connected area).
    Color([u8; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Transparent,
    Color([u8; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub mode: Mode,
    /// 0..=255; Euclidean RGB distance from the reference colour.
    pub tolerance: u8,
    /// Pixels of soft edge inside the kept object (0 disables feathering).
    pub feather: u32,
    pub target: Target,
}

impl Default for Options {
    fn default() -> Self {
        Options { mode: Mode::Corners, tolerance: 32, feather: 0, target: Target::Transparent }
    }
}

fn close(a: [u8; 3], b: [u8; 3], tol_sq: i32) -> bool {
    let dr = a[0] as i32 - b[0] as i32;
    let dg = a[1] as i32 - b[1] as i32;
    let db = a[2] as i32 - b[2] as i32;
    dr * dr + dg * dg + db * db <= tol_sq
}

fn rgb(p: &Rgba<u8>) -> [u8; 3] {
    [p.0[0], p.0[1], p.0[2]]
}

/// Which pixels are considered background.
pub fn removed_mask(img: &RgbaImage, opt: &Options) -> Vec<bool> {
    let (w, h) = img.dimensions();
    let n = (w * h) as usize;
    let tol_sq = (opt.tolerance as i32) * (opt.tolerance as i32);
    let px = |i: usize| img.get_pixel((i as u32) % w, (i as u32) / w);
    let mut removed = vec![false; n];
    for i in 0..n {
        if px(i).0[3] == 0 {
            removed[i] = true; // already transparent
        }
    }
    match opt.mode {
        Mode::Color(key) => {
            for i in 0..n {
                if close(rgb(px(i)), key, tol_sq) {
                    removed[i] = true;
                }
            }
        }
        Mode::Corners => {
            if w == 0 || h == 0 {
                return removed;
            }
            let corners = [0usize, (w - 1) as usize, ((h - 1) * w) as usize, (h * w - 1) as usize];
            let colors: Vec<[u8; 3]> = corners.iter().map(|&i| rgb(px(i))).collect();
            // The background colour is the corner colour that agrees with the most corners.
            let mut ref_color = colors[0];
            let mut best = 0usize;
            for &c in &colors {
                let count = colors.iter().filter(|&&o| close(o, c, tol_sq)).count();
                if count > best {
                    best = count;
                    ref_color = c;
                }
            }
            for &seed in &corners {
                if !removed[seed] && close(rgb(px(seed)), ref_color, tol_sq) {
                    flood(img, &mut removed, seed, ref_color, tol_sq);
                }
            }
        }
        Mode::Seed { x, y } => {
            if x < w && y < h {
                let seed = (y * w + x) as usize;
                if !removed[seed] {
                    flood(img, &mut removed, seed, rgb(px(seed)), tol_sq);
                }
            }
        }
    }
    removed
}

fn flood(img: &RgbaImage, removed: &mut [bool], seed: usize, ref_color: [u8; 3], tol_sq: i32) {
    let (w, h) = img.dimensions();
    let mut q = VecDeque::new();
    removed[seed] = true;
    q.push_back(seed);
    while let Some(i) = q.pop_front() {
        let x = (i as u32) % w;
        let y = (i as u32) / w;
        let mut try_push = |nx: u32, ny: u32| {
            let j = (ny * w + nx) as usize;
            if !removed[j] && close(rgb(img.get_pixel(nx, ny)), ref_color, tol_sq) {
                removed[j] = true;
                q.push_back(j);
            }
        };
        if x > 0 {
            try_push(x - 1, y);
        }
        if x + 1 < w {
            try_push(x + 1, y);
        }
        if y > 0 {
            try_push(x, y - 1);
        }
        if y + 1 < h {
            try_push(x, y + 1);
        }
    }
}

/// Distance (in pixels) from each kept pixel to the nearest removed pixel, up to `feather`.
fn feather_dist(removed: &[bool], w: u32, h: u32, feather: u32) -> Vec<u32> {
    let n = (w * h) as usize;
    let mut dist = vec![u32::MAX; n];
    if feather == 0 {
        return dist;
    }
    let mut q = VecDeque::new();
    for i in 0..n {
        if removed[i] {
            dist[i] = 0;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        let d = dist[i];
        if d >= feather {
            continue;
        }
        let x = (i as u32) % w;
        let y = (i as u32) / w;
        let mut visit = |nx: u32, ny: u32| {
            let j = (ny * w + nx) as usize;
            if dist[j] == u32::MAX {
                dist[j] = d + 1;
                q.push_back(j);
            }
        };
        if x > 0 {
            visit(x - 1, y);
        }
        if x + 1 < w {
            visit(x + 1, y);
        }
        if y > 0 {
            visit(x, y - 1);
        }
        if y + 1 < h {
            visit(x, y + 1);
        }
    }
    dist
}

fn mix(a: u8, b: u8, b_weight: f32) -> u8 {
    (a as f32 * (1.0 - b_weight) + b as f32 * b_weight).round().clamp(0.0, 255.0) as u8
}

/// Returns a copy with the background removed (transparent or filled with a colour) and an optionally feathered edge.
pub fn remove_bg(img: &RgbaImage, opt: &Options) -> RgbaImage {
    let (w, h) = img.dimensions();
    let removed = removed_mask(img, opt);
    let dist = feather_dist(&removed, w, h, opt.feather);
    let mut out = img.clone();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let p = out.get_pixel_mut(x, y);
            if removed[i] {
                *p = match opt.target {
                    Target::Transparent => Rgba([0, 0, 0, 0]),
                    Target::Color(c) => Rgba([c[0], c[1], c[2], 255]),
                };
                continue;
            }
            let d = dist[i];
            if opt.feather > 0 && d != u32::MAX && d >= 1 && d <= opt.feather {
                let fade = 1.0 - d as f32 / (opt.feather + 1) as f32; // 1 at the edge -> ~0 inward
                match opt.target {
                    Target::Transparent => {
                        p.0[3] = (p.0[3] as f32 * (1.0 - fade)).round().clamp(0.0, 255.0) as u8;
                    }
                    Target::Color(c) => {
                        for k in 0..3 {
                            p.0[k] = mix(p.0[k], c[k], fade);
                        }
                    }
                }
            }
        }
    }
    out
}

/// Picks the seed colour for the GUI when the user clicks on the preview.
#[cfg(test)]
pub fn color_at(img: &RgbaImage, x: u32, y: u32) -> Option<[u8; 3]> {
    if x < img.width() && y < img.height() { Some(rgb(img.get_pixel(x, y))) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 10x10 white image with a 4x4 red square at (3..7, 3..7), plus a white hole inside the square (5,5).
    fn sample() -> RgbaImage {
        let mut img = RgbaImage::from_pixel(10, 10, Rgba([255, 255, 255, 255]));
        for y in 3..7 {
            for x in 3..7 {
                img.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        img
    }

    #[test]
    fn corners_mode_removes_the_connected_background_but_not_the_object() {
        let img = sample();
        let opt = Options { mode: Mode::Corners, tolerance: 20, ..Default::default() };
        let out = remove_bg(&img, &opt);
        assert_eq!(out.get_pixel(0, 0).0, [0, 0, 0, 0]);
        assert_eq!(out.get_pixel(9, 9).0, [0, 0, 0, 0]);
        assert_eq!(out.get_pixel(3, 3).0, [255, 0, 0, 255]);
        let m = removed_mask(&img, &opt);
        assert!(m.iter().filter(|&&r| r).count() == 100 - 16);

        let tol0 = Options { tolerance: 0, ..opt };
        let mut near = img.clone();
        near.put_pixel(0, 0, Rgba([250, 250, 250, 255]));
        let m0 = removed_mask(&near, &tol0);
        assert!(m0[1], "(1,0) is pure white and connected");
        assert!(!m0[0], "corner colour [250,250,250] differs from white neighbours at tol 0");
        let m10 = removed_mask(&near, &Options { tolerance: 10, ..tol0 });
        assert!(m10[0], "tol 10 covers a distance of ~8.66");
    }

    #[test]
    fn a_hole_inside_the_object_survives_flood_fill_but_not_colour_key() {
        let mut img = sample();
        img.put_pixel(5, 5, Rgba([255, 255, 255, 255]));
        let corners = Options { mode: Mode::Corners, tolerance: 20, ..Default::default() };
        let out = remove_bg(&img, &corners);
        assert_eq!(out.get_pixel(5, 5).0, [255, 255, 255, 255], "hole is not connected to the corners");
        let key = Options { mode: Mode::Color([255, 255, 255]), tolerance: 20, ..Default::default() };
        let out = remove_bg(&img, &key);
        assert_eq!(out.get_pixel(5, 5).0, [0, 0, 0, 0], "colour key removes every white pixel");
        assert_eq!(out.get_pixel(0, 0).0, [0, 0, 0, 0]);
        assert_eq!(out.get_pixel(3, 3).0, [255, 0, 0, 255]);
    }

    #[test]
    fn seed_mode_only_removes_the_clicked_region_and_fill_colour_is_applied() {
        let mut img = sample();
        img.put_pixel(5, 5, Rgba([255, 255, 255, 255]));
        let opt = Options { mode: Mode::Seed { x: 5, y: 5 }, tolerance: 10, target: Target::Color([0, 255, 0]), ..Default::default() };
        let out = remove_bg(&img, &opt);
        assert_eq!(out.get_pixel(5, 5).0, [0, 255, 0, 255]);
        assert_eq!(out.get_pixel(0, 0).0, [255, 255, 255, 255], "outer background untouched");
        assert_eq!(out.get_pixel(4, 4).0, [255, 0, 0, 255]);
        assert_eq!(color_at(&img, 3, 3), Some([255, 0, 0]));
        assert_eq!(color_at(&img, 30, 3), None);
        // out of range seed removes nothing
        let oob = Options { mode: Mode::Seed { x: 99, y: 99 }, ..Default::default() };
        assert!(removed_mask(&img, &oob).iter().all(|&r| !r));
    }

    #[test]
    fn feather_fades_the_kept_edge_inward() {
        // left half white background, right half solid red object (x >= 4)
        let mut img = RgbaImage::from_pixel(10, 10, Rgba([255, 255, 255, 255]));
        for y in 0..10 {
            for x in 4..10 {
                img.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        let opt = Options { mode: Mode::Corners, tolerance: 10, feather: 2, target: Target::Transparent };
        let out = remove_bg(&img, &opt);
        assert_eq!(out.get_pixel(3, 5).0[3], 0, "background transparent");
        assert_eq!(out.get_pixel(4, 5).0, [255, 0, 0, 85], "d=1 of 3 steps");
        assert_eq!(out.get_pixel(5, 5).0, [255, 0, 0, 170], "d=2");
        assert_eq!(out.get_pixel(6, 5).0, [255, 0, 0, 255], "interior untouched");
        assert_eq!(out.get_pixel(9, 5).0, [255, 0, 0, 255]);

        let fill = Options { feather: 1, target: Target::Color([0, 0, 255]), ..opt };
        let out = remove_bg(&img, &fill);
        assert_eq!(out.get_pixel(0, 5).0, [0, 0, 255, 255]);
        let e = out.get_pixel(4, 5).0;
        assert!(e[0] >= 127 && e[0] <= 128 && e[2] >= 127 && e[2] <= 128 && e[3] == 255, "half mix at the edge: {e:?}");
        assert_eq!(out.get_pixel(5, 5).0, [255, 0, 0, 255]);
    }
}
