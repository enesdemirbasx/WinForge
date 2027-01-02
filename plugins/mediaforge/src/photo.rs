//! Non-destructive photo edits: geometry (rotate, flip, crop, resize), tone (brightness, contrast,
//! saturation), filters (grayscale, sepia, invert, warm, cool, vintage), blur, sharpen, auto contrast.
use image::{DynamicImage, GenericImageView, imageops};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Adjust {
    /// -100..=100
    pub brightness: i32,
    /// -100..=100
    pub contrast: i32,
    /// -100..=100
    pub saturation: i32,
}

impl Adjust {
    pub fn is_identity(&self) -> bool {
        self.brightness == 0 && self.contrast == 0 && self.saturation == 0
    }
}

/// Rotates clockwise by `deg` (any value; multiples of 90 are exact).
pub fn rotate(img: &DynamicImage, deg: i32) -> DynamicImage {
    match deg.rem_euclid(360) {
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        _ => img.clone(),
    }
}

pub fn flip(img: &DynamicImage, horizontal: bool) -> DynamicImage {
    if horizontal { img.fliph() } else { img.flipv() }
}

/// Crops to `(x, y, w, h)` clamped to the image; errors when the result would be empty.
pub fn crop(img: &DynamicImage, x: u32, y: u32, w: u32, h: u32) -> Result<DynamicImage, String> {
    let (iw, ih) = img.dimensions();
    let x = x.min(iw);
    let y = y.min(ih);
    let w = w.min(iw - x);
    let h = h.min(ih - y);
    if w == 0 || h == 0 {
        return Err(format!("crop area is empty (image is {iw}x{ih})"));
    }
    Ok(img.crop_imm(x, y, w, h))
}

/// Scales to a bounding box, keeping the aspect ratio (Lanczos3). `None` keeps that side free.
pub fn fit(img: &DynamicImage, max_w: Option<u32>, max_h: Option<u32>) -> Result<DynamicImage, String> {
    let (iw, ih) = img.dimensions();
    let (w, h) = match (max_w.filter(|&v| v > 0), max_h.filter(|&v| v > 0)) {
        (None, None) => return Err("resize needs a width or a height".into()),
        (Some(w), None) => (w, ((ih as f64 * w as f64 / iw as f64).round() as u32).max(1)),
        (None, Some(h)) => (((iw as f64 * h as f64 / ih as f64).round() as u32).max(1), h),
        (Some(w), Some(h)) => {
            let s = (w as f64 / iw as f64).min(h as f64 / ih as f64);
            (((iw as f64 * s).round() as u32).max(1), ((ih as f64 * s).round() as u32).max(1))
        }
    };
    Ok(img.resize_exact(w, h, imageops::FilterType::Lanczos3))
}

/// Scales to exactly `(w, h)` (image may be distorted).
pub fn resize_exact(img: &DynamicImage, w: u32, h: u32) -> Result<DynamicImage, String> {
    if w == 0 || h == 0 {
        return Err("resize needs a width and a height above zero".into());
    }
    Ok(img.resize_exact(w, h, imageops::FilterType::Lanczos3))
}

/// Applies brightness, contrast and saturation in one pass (alpha is untouched).
pub fn adjust(img: &DynamicImage, a: &Adjust) -> DynamicImage {
    if a.is_identity() {
        return img.clone();
    }
    let mut rgba = img.to_rgba8();
    let b = a.brightness.clamp(-100, 100) as f32 * 2.55;
    let c = a.contrast.clamp(-100, 100) as f32 * 2.55;
    let cf = (259.0 * (c + 255.0)) / (255.0 * (259.0 - c));
    let sat = 1.0 + a.saturation.clamp(-100, 100) as f32 / 100.0;
    for p in rgba.pixels_mut() {
        let mut v = [p.0[0] as f32, p.0[1] as f32, p.0[2] as f32];
        for ch in &mut v {
            *ch = (*ch + b - 128.0) * cf + 128.0;
        }
        let l = 0.299 * v[0] + 0.587 * v[1] + 0.114 * v[2];
        for ch in &mut v {
            *ch = l + (*ch - l) * sat;
        }
        for k in 0..3 {
            p.0[k] = v[k].round().clamp(0.0, 255.0) as u8;
        }
    }
    DynamicImage::ImageRgba8(rgba)
}

fn map_rgb(img: &DynamicImage, f: impl Fn(u8, u8, u8) -> [u8; 3]) -> DynamicImage {
    let mut rgba = img.to_rgba8();
    for p in rgba.pixels_mut() {
        let o = f(p.0[0], p.0[1], p.0[2]);
        p.0[..3].copy_from_slice(&o);
    }
    DynamicImage::ImageRgba8(rgba)
}

pub fn grayscale(img: &DynamicImage) -> DynamicImage {
    map_rgb(img, |r, g, b| {
        let l = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32).round() as u8;
        [l, l, l]
    })
}

pub fn sepia(img: &DynamicImage) -> DynamicImage {
    map_rgb(img, |r, g, b| {
        let (r, g, b) = (r as f32, g as f32, b as f32);
        [(0.393 * r + 0.769 * g + 0.189 * b).min(255.0) as u8, (0.349 * r + 0.686 * g + 0.168 * b).min(255.0) as u8, (0.272 * r + 0.534 * g + 0.131 * b).min(255.0) as u8]
    })
}

pub fn invert(img: &DynamicImage) -> DynamicImage {
    map_rgb(img, |r, g, b| [255 - r, 255 - g, 255 - b])
}

fn gain(img: &DynamicImage, r: f32, g: f32, b: f32) -> DynamicImage {
    map_rgb(img, |pr, pg, pb| [(pr as f32 * r).min(255.0) as u8, (pg as f32 * g).min(255.0) as u8, (pb as f32 * b).min(255.0) as u8])
}

/// Named one-click looks: `grayscale`, `sepia`, `invert`, `warm`, `cool`, `vintage`, `auto`.
pub fn preset(img: &DynamicImage, name: &str) -> Result<DynamicImage, String> {
    Ok(match name.trim().to_ascii_lowercase().as_str() {
        "none" | "" => img.clone(),
        "grayscale" | "gray" | "grey" => grayscale(img),
        "sepia" => sepia(img),
        "invert" | "negative" => invert(img),
        "warm" => gain(img, 1.10, 1.02, 0.88),
        "cool" => gain(img, 0.88, 1.0, 1.12),
        "vintage" => adjust(&gain(&sepia(img), 1.05, 1.0, 0.92), &Adjust { brightness: 6, contrast: -12, saturation: -10 }),
        "auto" => auto_contrast(img),
        other => return Err(format!("unknown photo preset: {other}")),
    })
}

/// Stretches the luminance range to the full 0..255.
pub fn auto_contrast(img: &DynamicImage) -> DynamicImage {
    let rgba = img.to_rgba8();
    let (mut lo, mut hi) = (255u8, 0u8);
    for p in rgba.pixels().filter(|p| p.0[3] > 0) {
        let l = (0.299 * p.0[0] as f32 + 0.587 * p.0[1] as f32 + 0.114 * p.0[2] as f32).round() as u8;
        lo = lo.min(l);
        hi = hi.max(l);
    }
    if hi <= lo {
        return img.clone();
    }
    let span = (hi - lo) as f32;
    map_rgb(img, |r, g, b| {
        let f = |v: u8| (((v as f32 - lo as f32) * 255.0 / span).round().clamp(0.0, 255.0)) as u8;
        [f(r), f(g), f(b)]
    })
}

/// Gaussian blur with the given sigma.
pub fn blur(img: &DynamicImage, sigma: f32) -> Result<DynamicImage, String> {
    if !(sigma.is_finite() && sigma > 0.0 && sigma <= 100.0) {
        return Err("blur radius must be between 0 and 100".into());
    }
    Ok(img.blur(sigma))
}

/// Unsharp mask: `amount` 0..=100, `threshold` 0..=255 (default 2).
pub fn sharpen(img: &DynamicImage, amount: f32, threshold: i32) -> Result<DynamicImage, String> {
    if !(amount.is_finite() && (0.0..=100.0).contains(&amount)) {
        return Err("sharpen amount must be between 0 and 100".into());
    }
    if amount == 0.0 {
        return Ok(img.clone());
    }
    Ok(img.unsharpen(amount, threshold.clamp(0, 255)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn sample(w: u32, h: u32) -> DynamicImage {
        let mut img = RgbaImage::new(w, h);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = Rgba([(x * 10) as u8, (y * 20) as u8, 60, 255]);
        }
        // bright dot for blur/sharpen checks
        img.put_pixel(w / 2, h / 2, Rgba([255, 255, 255, 255]));
        DynamicImage::ImageRgba8(img)
    }

    #[test]
    fn geometry_ops_change_dimensions_as_expected() {
        let img = sample(8, 4);
        assert_eq!(rotate(&img, 90).dimensions(), (4, 8));
        assert_eq!(rotate(&img, 180).dimensions(), (8, 4));
        assert_eq!(rotate(&img, 270).dimensions(), (4, 8));
        assert_eq!(rotate(&img, 0).dimensions(), (8, 4));
        let r = rotate(&img, 90).to_rgba8();
        assert_eq!(r.get_pixel(3, 0).0, img.to_rgba8().get_pixel(0, 0).0, "clockwise: top-left goes to top-right");
        let f = flip(&img, true).to_rgba8();
        assert_eq!(f.get_pixel(7, 0).0, img.to_rgba8().get_pixel(0, 0).0);
        assert_eq!(flip(&img, false).to_rgba8().get_pixel(0, 3).0, img.to_rgba8().get_pixel(0, 0).0);
        let c = crop(&img, 2, 1, 3, 2).unwrap();
        assert_eq!(c.dimensions(), (3, 2));
        assert_eq!(c.to_rgba8().get_pixel(0, 0).0, img.to_rgba8().get_pixel(2, 1).0);
        assert_eq!(crop(&img, 2, 1, 100, 100).unwrap().dimensions(), (6, 3), "clamped");
        assert!(crop(&img, 8, 0, 4, 4).is_err());
        assert_eq!(fit(&img, Some(4), None).unwrap().dimensions(), (4, 2));
        assert_eq!(fit(&img, None, Some(8)).unwrap().dimensions(), (16, 8));
        assert_eq!(fit(&img, Some(4), Some(4)).unwrap().dimensions(), (4, 2), "keeps aspect inside box");
        assert!(fit(&img, None, None).is_err());
        assert_eq!(resize_exact(&img, 5, 5).unwrap().dimensions(), (5, 5));
        assert!(resize_exact(&img, 0, 5).is_err());
    }

    #[test]
    fn tone_and_filters_do_what_they_say() {
        let img = DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 4, Rgba([100, 120, 140, 255])));
        let up = adjust(&img, &Adjust { brightness: 20, contrast: 0, saturation: 0 }).to_rgba8();
        assert!(up.get_pixel(0, 0).0[0] > 145);
        let down = adjust(&img, &Adjust { brightness: -20, contrast: 0, saturation: 0 }).to_rgba8();
        assert!(down.get_pixel(0, 0).0[0] < 60);
        assert_eq!(adjust(&img, &Adjust::default()).to_rgba8().get_pixel(0, 0).0, [100, 120, 140, 255]);
        let grey = adjust(&img, &Adjust { brightness: 0, contrast: 0, saturation: -100 }).to_rgba8();
        let p = grey.get_pixel(0, 0).0;
        assert!(p[0] == p[1] && p[1] == p[2], "desaturated pixel {p:?}");
        assert_eq!(adjust(&img, &Adjust { brightness: 0, contrast: 100, saturation: 0 }).to_rgba8().get_pixel(0, 0).0[3], 255, "alpha kept");

        let g = grayscale(&img).to_rgba8().get_pixel(0, 0).0;
        assert!(g[0] == g[1] && g[1] == g[2]);
        let s = sepia(&img).to_rgba8().get_pixel(0, 0).0;
        assert!(s[0] > s[2], "sepia is warm: {s:?}");
        assert_eq!(invert(&img).to_rgba8().get_pixel(0, 0).0, [155, 135, 115, 255]);
        assert!(preset(&img, "warm").unwrap().to_rgba8().get_pixel(0, 0).0[0] > 100);
        assert!(preset(&img, "cool").unwrap().to_rgba8().get_pixel(0, 0).0[2] > 140);
        assert_eq!(preset(&img, "none").unwrap().dimensions(), (4, 4));
        assert!(preset(&img, "vintage").is_ok());
        assert!(preset(&img, "nope").is_err());

        let low = DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 4, Rgba([100, 100, 100, 255])));
        let mut low = low.to_rgba8();
        low.put_pixel(0, 0, Rgba([200, 200, 200, 255]));
        let ac = auto_contrast(&DynamicImage::ImageRgba8(low)).to_rgba8();
        assert_eq!(ac.get_pixel(1, 1).0[0], 0);
        assert_eq!(ac.get_pixel(0, 0).0[0], 255);
        let flat = DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 4, Rgba([90, 90, 90, 255])));
        assert_eq!(auto_contrast(&flat).to_rgba8().get_pixel(0, 0).0[0], 90, "flat image unchanged");
    }

    #[test]
    fn blur_and_sharpen_work_and_reject_bad_input() {
        let img = sample(9, 9);
        let b = blur(&img, 2.0).unwrap().to_rgba8();
        let center = b.get_pixel(4, 4).0[0];
        assert!(center > 30 && center < 255, "dot spread to neighbours: {center}");
        assert!(blur(&img, 0.0).is_err());
        assert!(blur(&img, -1.0).is_err());
        assert!(blur(&img, f32::NAN).is_err());
        assert_eq!(sharpen(&img, 0.0, 2).unwrap().dimensions(), (9, 9));
        assert!(sharpen(&img, 30.0, 2).is_ok());
        assert!(sharpen(&img, 150.0, 2).is_err());
    }
}
