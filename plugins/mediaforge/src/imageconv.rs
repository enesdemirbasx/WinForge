//! Still-image loading and saving for every format the `image` crate handles without ffmpeg.
use image::RgbImage;
use image::codecs::bmp::BmpEncoder;
use image::codecs::farbfeld::FarbfeldEncoder;
use image::codecs::hdr::HdrEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::pnm::{PnmEncoder, PnmSubtype, SampleEncoding};
use image::codecs::tga::TgaEncoder;
use image::codecs::webp::WebPEncoder;
use image::{DynamicImage, ExtendedColorType, GenericImageView, ImageFormat, Rgb};
use std::io::Cursor;
use std::path::Path;

pub fn load_bytes(bytes: &[u8]) -> Result<DynamicImage, String> {
    image::load_from_memory(bytes).map_err(|e| format!("image: {e}"))
}

/// Loads a still image; anything the `image` crate cannot read (GIF, AVIF, some TIFF/HEIF) is decoded through ffmpeg.
pub fn load(path: &Path) -> Result<DynamicImage, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    match load_bytes(&bytes) {
        Ok(img) => Ok(img),
        Err(first) => {
            // Some formats (e.g. TGA) have no magic signature, so retry using the file extension.
            if let Ok(fmt) = ImageFormat::from_path(path)
                && let Ok(img) = image::load_from_memory_with_format(&bytes, fmt)
            {
                return Ok(img);
            }
            let png = crate::ffmpeg::decode_image(path).map_err(|e| format!("{first}; ffmpeg: {e}"))?;
            load_bytes(&png).map_err(|e| format!("{}: {e}", path.display()))
        }
    }
}

/// Alpha is blended over `bg` (used for formats without transparency such as JPEG).
pub fn flatten(img: &DynamicImage, bg: [u8; 3]) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = RgbImage::new(w, h);
    for (p, o) in rgba.pixels().zip(out.pixels_mut()) {
        let a = p.0[3] as u32;
        for c in 0..3 {
            o.0[c] = ((p.0[c] as u32 * a + bg[c] as u32 * (255 - a) + 127) / 255) as u8;
        }
    }
    out
}

fn ferr(e: image::ImageError) -> String {
    e.to_string()
}

/// Scales any image down/up to `(w, h)` with Lanczos3 and returns RGBA8.
#[cfg(test)]
pub fn resized_rgba(img: &DynamicImage, w: u32, h: u32) -> Vec<u8> {
    let r = img.resize_exact(w.max(1), h.max(1), image::imageops::FilterType::Lanczos3).to_rgba8();
    r.into_raw()
}

/// Encodes `img` to a built-in (`Backend::RustImage`) format id. `quality` (1..=100) applies to JPEG only; `bg` fills transparency for JPEG.
pub fn encode(img: &DynamicImage, id: &str, quality: u8, bg: [u8; 3]) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return Err("image has zero size".into());
    }
    match id {
        "png" => {
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png).map_err(ferr)?;
        }
        "jpg" | "jpeg" => {
            JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100)).encode_image(&flatten(img, bg)).map_err(ferr)?;
        }
        "bmp" => {
            let rgba = img.to_rgba8();
            BmpEncoder::new(&mut buf).encode(rgba.as_raw().as_slice(), w, h, ExtendedColorType::Rgba8).map_err(ferr)?;
        }
        "webp" => {
            let rgba = img.to_rgba8();
            WebPEncoder::new_lossless(&mut buf).encode(rgba.as_raw(), w, h, ExtendedColorType::Rgba8).map_err(ferr)?;
        }
        "ico" => return crate::ico::encode(img),
        "tga" => {
            let rgba = img.to_rgba8();
            TgaEncoder::new(&mut buf).encode(rgba.as_raw(), w, h, ExtendedColorType::Rgba8).map_err(ferr)?;
        }
        "pbm" => {
            let luma: Vec<u8> = img.to_luma8().iter().map(|&v| if v > 127 { 1 } else { 0 }).collect();
            PnmEncoder::new(&mut buf).with_subtype(PnmSubtype::Bitmap(SampleEncoding::Binary)).encode(&luma[..], w, h, ExtendedColorType::L8).map_err(ferr)?;
        }
        "pgm" => {
            let luma = img.to_luma8();
            PnmEncoder::new(&mut buf).with_subtype(PnmSubtype::Graymap(SampleEncoding::Binary)).encode(luma.as_raw().as_slice(), w, h, ExtendedColorType::L8).map_err(ferr)?;
        }
        "ppm" => {
            let rgb = img.to_rgb8();
            PnmEncoder::new(&mut buf).with_subtype(PnmSubtype::Pixmap(SampleEncoding::Binary)).encode(rgb.as_raw().as_slice(), w, h, ExtendedColorType::Rgb8).map_err(ferr)?;
        }
        "hdr" => {
            let f: Vec<Rgb<f32>> = img.to_rgb32f().pixels().map(|p| Rgb([p[0], p[1], p[2]])).collect();
            HdrEncoder::new(&mut buf).encode(&f, w as usize, h as usize).map_err(ferr)?;
        }
        "ff" => {
            let raw: Vec<u8> = img.to_rgba16().iter().flat_map(|v| v.to_ne_bytes()).collect();
            FarbfeldEncoder::new(&mut buf).encode(&raw, w, h).map_err(ferr)?;
        }
        other => return Err(format!("format {other} is not handled by the in-process image encoder")),
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn sample() -> DynamicImage {
        let mut img = RgbaImage::from_pixel(20, 10, Rgba([10, 200, 30, 255]));
        img.put_pixel(1, 1, Rgba([255, 0, 0, 0]));
        DynamicImage::ImageRgba8(img)
    }

    #[test]
    fn every_rust_image_format_encodes_and_decodes() {
        let img = sample();
        for id in ["png", "jpg", "bmp", "webp", "tga", "pbm", "pgm", "ppm", "hdr", "ff"] {
            let out = encode(&img, id, 85, [255, 255, 255]).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert!(!out.is_empty(), "{id}");
            let back = if id == "tga" {
                let dir = std::env::temp_dir().join(format!("mf-tga-{}", std::process::id()));
                let _ = std::fs::remove_dir_all(&dir);
                std::fs::create_dir_all(&dir).unwrap();
                let p = dir.join("x.tga");
                std::fs::write(&p, &out).unwrap();
                let img = load(&p).unwrap_or_else(|e| panic!("tga load: {e}"));
                let _ = std::fs::remove_dir_all(&dir);
                img
            } else {
                load_bytes(&out).unwrap_or_else(|e| panic!("{id} decode: {e}"))
            };
            assert_eq!(back.dimensions(), (20, 10), "{id}");
        }
        let png = encode(&img, "png", 90, [0, 0, 0]).unwrap();
        let back = load_bytes(&png).unwrap().to_rgba8();
        assert_eq!(back.get_pixel(1, 1).0[3], 0, "PNG keeps alpha");
        let jpg = encode(&img, "jpeg", 95, [255, 255, 255]).unwrap();
        let jb = load_bytes(&jpg).unwrap().to_rgb8();
        let p = jb.get_pixel(1, 1).0;
        assert!(p[0] > 200 && p[1] > 200 && p[2] > 200, "alpha blended to white: {p:?}");
        let small = encode(&img, "jpg", 10, [0, 0, 0]).unwrap();
        assert!(small.len() < jpg.len());
        assert!(encode(&img, "gif", 90, [0, 0, 0]).is_err());
        assert!(load_bytes(b"not an image").is_err());
    }

    #[test]
    fn flatten_and_resize_behave() {
        let img = sample();
        let flat = flatten(&img, [0, 0, 0]);
        assert_eq!(flat.get_pixel(1, 1).0, [0, 0, 0]);
        assert_eq!(flat.get_pixel(0, 0).0, [10, 200, 30]);
        let r = resized_rgba(&img, 5, 5);
        assert_eq!(r.len(), 5 * 5 * 4);
    }
}
