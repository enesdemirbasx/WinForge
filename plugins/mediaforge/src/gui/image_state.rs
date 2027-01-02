//! Holds the open image: full-resolution pixels plus a smaller copy used for live preview.
use image::{DynamicImage, imageops::{self, FilterType}};
use std::path::Path;
use std::path::PathBuf;

const MAX_PREVIEW: u32 = 1280;

pub struct Loaded {
    pub path: PathBuf,
    pub full: DynamicImage,
    pub small: DynamicImage,
}

fn shrink(img: &DynamicImage) -> DynamicImage {
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    let m = w.max(h);
    if m == 0 || m <= MAX_PREVIEW {
        return DynamicImage::ImageRgba8(rgba);
    }
    let nw = ((w as u64 * MAX_PREVIEW as u64 + m as u64 / 2) / m as u64).max(1) as u32;
    let nh = ((h as u64 * MAX_PREVIEW as u64 + m as u64 / 2) / m as u64).max(1) as u32;
    DynamicImage::ImageRgba8(imageops::resize(&rgba, nw, nh, FilterType::Triangle))
}

impl Loaded {
    pub fn open(path: &Path) -> Result<Self, String> {
        let full = crate::imageconv::load(path)?;
        let small = shrink(&full);
        Ok(Self { path: path.to_path_buf(), full, small })
    }

    pub fn set(&mut self, full: DynamicImage) {
        self.small = shrink(&full);
        self.full = full;
    }

    pub fn dims(&self) -> (u32, u32) {
        (self.full.width(), self.full.height())
    }

    /// Maps a preview-size coordinate to the full image.
    pub fn to_full(&self, x: u32, y: u32) -> Option<(u32, u32)> {
        let (fw, fh) = (self.full.width(), self.full.height());
        let (sw, sh) = (self.small.width(), self.small.height());
        if fw == 0 || fh == 0 || sw == 0 || sh == 0 {
            return None;
        }
        let fx = (((x as f64 + 0.5) * fw as f64 / sw as f64).floor() as u32).min(fw - 1);
        let fy = (((y as f64 + 0.5) * fh as f64 / sh as f64).floor() as u32).min(fh - 1);
        Some((fx, fy))
    }

    /// Maps a full-image coordinate to the preview copy.
    #[cfg(test)]
    pub fn to_small(&self, x: u32, y: u32) -> Option<(u32, u32)> {
        let (fw, fh) = (self.full.width(), self.full.height());
        let (sw, sh) = (self.small.width(), self.small.height());
        if fw == 0 || fh == 0 || sw == 0 || sh == 0 {
            return None;
        }
        let sx = (((x as f64 + 0.5) * sw as f64 / fw as f64).floor() as u32).min(sw - 1);
        let sy = (((y as f64 + 0.5) * sh as f64 / fh as f64).floor() as u32).min(sh - 1);
        Some((sx, sy))
    }

    /// Preview scale relative to the full image (1.0 when the preview is not shrunk).
    #[cfg(test)]
    pub fn scale(&self) -> f32 {
        let fw = self.full.width();
        if fw == 0 { 1.0 } else { self.small.width() as f32 / fw as f32 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::GenericImageView;

    #[test]
    fn shrink_keeps_small_images() {
        let img = DynamicImage::new_rgba8(4, 4);
        let s = shrink(&img);
        assert_eq!(s.dimensions(), (4, 4));
    }

    #[test]
    fn coordinates_map_between_sizes() {
        let full = DynamicImage::new_rgba8(400, 200);
        let small = shrink(&full);
        let l = Loaded { path: PathBuf::from("x.png"), full, small };
        assert_eq!(l.dims(), (400, 200));
        assert!((l.scale() - 1.0).abs() < 1e-6);
        assert_eq!(l.to_full(0, 0), Some((0, 0)));
        assert_eq!(l.to_full(399, 199), Some((399, 199)));
        assert_eq!(l.to_small(399, 199), Some((399, 199)));
    }
}
