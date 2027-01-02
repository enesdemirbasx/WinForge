//! Multi-size Windows icon (`.ico`) writer: 256 px stored as PNG, smaller sizes as 32-bit BMP with an AND mask.
use image::{DynamicImage, ImageFormat, RgbaImage, imageops::FilterType};
use std::io::Cursor;

pub const SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

/// Sizes to emit for an image: every standard size up to its larger side (always at least 16).
pub fn sizes_for(img: &DynamicImage) -> Vec<u32> {
    let max = img.width().max(img.height());
    let v: Vec<u32> = SIZES.iter().copied().filter(|&s| s <= max).collect();
    if v.is_empty() { vec![16] } else { v }
}

/// Center-pads an image on a transparent square of side `max(w, h)`.
pub fn square(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    if w == h {
        return img.clone();
    }
    let side = w.max(h);
    let mut out = RgbaImage::from_pixel(side, side, image::Rgba([0, 0, 0, 0]));
    let ox = (side - w) / 2;
    let oy = (side - h) / 2;
    image::imageops::overlay(&mut out, img, ox as i64, oy as i64);
    out
}

fn png_bytes(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(buf)
}

/// 32-bit BGRA bottom-up DIB followed by the 1-bit AND mask.
fn bmp_dib(img: &RgbaImage) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let mut out = Vec::with_capacity(40 + (w * h * 4) as usize + (w * 4 * h) as usize);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&((h * 2) as i32).to_le_bytes()); // XOR + AND masks
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&0u32.to_le_bytes()); // size, may be 0 for BI_RGB
    out.extend_from_slice(&[0u8; 16]);
    for y in (0..h).rev() {
        for x in 0..w {
            let p = img.get_pixel(x, y).0;
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    let stride = w.div_ceil(32) * 4;
    for y in (0..h).rev() {
        let mut row = vec![0u8; stride as usize];
        for x in 0..w {
            if img.get_pixel(x, y).0[3] == 0 {
                row[(x / 8) as usize] |= 0x80 >> (x % 8);
            }
        }
        out.extend_from_slice(&row);
    }
    out
}

/// Encodes one icon frame (PNG for 256, BMP otherwise).
pub fn frame(sq: &RgbaImage, size: u32) -> Result<Vec<u8>, String> {
    let small = image::imageops::resize(sq, size, size, FilterType::Lanczos3);
    if size >= 256 {
        png_bytes(&DynamicImage::ImageRgba8(small))
    } else {
        Ok(bmp_dib(&small))
    }
}

/// Builds an `.ico` file from a list of square sizes.
pub fn encode_sizes(img: &DynamicImage, sizes: &[u32]) -> Result<Vec<u8>, String> {
    let sq = square(&img.to_rgba8());
    let mut images = Vec::new();
    for &s in sizes {
        if s == 0 || s > 256 {
            return Err(format!("icon size {s} is out of range (1..=256)"));
        }
        images.push((s, frame(&sq, s)?));
    }
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (s, data) in &images {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0); // palette
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &images {
        out.extend_from_slice(data);
    }
    Ok(out)
}

/// Multi-size icon with the standard sizes that fit the source image.
pub fn encode(img: &DynamicImage) -> Result<Vec<u8>, String> {
    encode_sizes(img, &sizes_for(img))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GenericImageView, Rgba};

    fn sample(w: u32, h: u32) -> DynamicImage {
        let mut img = RgbaImage::from_pixel(w, h, Rgba([200, 30, 40, 255]));
        img.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        DynamicImage::ImageRgba8(img)
    }

    #[test]
    fn writes_a_valid_multi_size_icon() {
        let img = sample(64, 32);
        let ico = encode(&img).unwrap();
        assert_eq!(&ico[..4], &[0, 0, 1, 0]);
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert_eq!(count, 5, "16, 24, 32, 48, 64");
        // directory entries are sorted by size and point inside the file
        for i in 0..count {
            let e = &ico[6 + i * 16..6 + (i + 1) * 16];
            let len = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
            let off = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
            assert!(off + len <= ico.len());
            let dim = [16u8, 24, 32, 48, 64][i];
            assert_eq!(e[0], dim);
        }
        let back = image::load_from_memory_with_format(&ico, ImageFormat::Ico).unwrap();
        assert_eq!(back.dimensions(), (64, 64));
        let big = encode_sizes(&img, &[256]).unwrap();
        let off = u32::from_le_bytes(big[18..22].try_into().unwrap()) as usize;
        assert_eq!(&big[off..off + 8], b"\x89PNG\r\n\x1a\n");
        let sq = square(&img.to_rgba8());
        assert_eq!(sq.dimensions(), (64, 64));
        assert_eq!(sq.get_pixel(0, 0).0[3], 0);
        assert_eq!(sq.get_pixel(16, 16).0, [200, 30, 40, 255]);
        assert!(encode_sizes(&img, &[512]).is_err());
        assert_eq!(sizes_for(&sample(8, 8)), vec![16]);
    }
}
