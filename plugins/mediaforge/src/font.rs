//! Small built-in 5x7 bitmap font used for watermarks and the GUI's own labels (no GDI font dependency).
use image::RgbaImage;

pub const GLYPH_W: u32 = 5;
pub const GLYPH_H: u32 = 7;

const BLANK: [u8; 5] = [0, 0, 0, 0, 0];

/// Column-major glyph table: each byte is one of 5 columns, bit 0 is the top row.
fn raw(c: char) -> Option<[u8; 5]> {
    let up = c.to_ascii_uppercase();
    Some(match up {
        '0' => [0x3E, 0x51, 0x49, 0x45, 0x3E],
        '1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        '2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        '3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        '4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        '5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        '6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        '7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        '8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        '9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        'A' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        'B' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        'C' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        'D' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        'E' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        'F' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        'G' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        'H' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        'I' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        'J' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        'K' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        'L' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        'N' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        'O' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        'P' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        'Q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        'R' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        'S' => [0x46, 0x49, 0x49, 0x49, 0x31],
        'T' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        'U' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        'V' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        'W' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        'X' => [0x63, 0x14, 0x08, 0x14, 0x63],
        'Y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        'Z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        ' ' => BLANK,
        '-' => [0x08, 0x08, 0x08, 0x08, 0x08],
        '_' => [0x40, 0x40, 0x40, 0x40, 0x40],
        '.' => [0x00, 0x60, 0x60, 0x00, 0x00],
        ':' => [0x00, 0x36, 0x36, 0x00, 0x00],
        '/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        '!' => [0x00, 0x00, 0x5F, 0x00, 0x00],
        '@' => [0x3E, 0x41, 0x5D, 0x59, 0x4E],
        '#' => [0x14, 0x7F, 0x14, 0x7F, 0x14],
        '+' => [0x08, 0x08, 0x3E, 0x08, 0x08],
        ',' => [0x00, 0x50, 0x30, 0x00, 0x00],
        '?' => [0x02, 0x01, 0x51, 0x09, 0x06],
        '=' => [0x14, 0x14, 0x14, 0x14, 0x14],
        '(' => [0x00, 0x1C, 0x22, 0x41, 0x00],
        ')' => [0x00, 0x41, 0x22, 0x1C, 0x00],
        '%' => [0x23, 0x13, 0x08, 0x64, 0x62],
        '&' => [0x36, 0x49, 0x55, 0x22, 0x50],
        '*' => [0x14, 0x08, 0x3E, 0x08, 0x14],
        _ => return None,
    })
}

/// Glyph for `c` (case-insensitive); unknown characters draw as a box.
pub fn glyph(c: char) -> [u8; 5] {
    raw(c).unwrap_or([0x7F, 0x41, 0x41, 0x41, 0x7F])
}

/// Pixel width of `text` at `scale` (1 px spacing between glyphs, no trailing gap).
pub fn text_width(text: &str, scale: u32) -> u32 {
    let n = text.chars().count() as u32;
    if n == 0 { 0 } else { (n * (GLYPH_W + 1) - 1) * scale.max(1) }
}

pub fn text_height(scale: u32) -> u32 {
    GLYPH_H * scale.max(1)
}

fn blend_px(px: &mut [u8], w: u32, h: u32, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let i = ((y as u32 * w + x as u32) * 4) as usize;
    let a = color[3] as u32;
    if a == 0 {
        return;
    }
    for c in 0..3 {
        px[i + c] = ((color[c] as u32 * a + px[i + c] as u32 * (255 - a) + 127) / 255) as u8;
    }
    let da = px[i + 3] as u32;
    px[i + 3] = (a + da * (255 - a) / 255).min(255) as u8;
}

/// Draws `text` into an RGBA8 buffer; with `shadow`, a dark copy is offset by one scaled pixel for readability.
#[allow(clippy::too_many_arguments)]
pub fn draw_text(px: &mut [u8], w: u32, h: u32, x: i32, y: i32, text: &str, scale: u32, color: [u8; 4], shadow: Option<[u8; 4]>) {
    let s = scale.max(1) as i32;
    let pass = |px: &mut [u8], ox: i32, oy: i32, col: [u8; 4]| {
        let mut cx = x + ox;
        for ch in text.chars() {
            let g = glyph(ch);
            for (c, &colbits) in g.iter().enumerate() {
                for r in 0..GLYPH_H {
                    if colbits & (1 << r) == 0 {
                        continue;
                    }
                    let bx = cx + c as i32 * s;
                    let by = y + oy + r as i32 * s;
                    for dy in 0..s {
                        for dx in 0..s {
                            blend_px(px, w, h, bx + dx, by + dy, col);
                        }
                    }
                }
            }
            cx += (GLYPH_W as i32 + 1) * s;
        }
    };
    if let Some(sh) = shadow {
        pass(px, s, s, sh);
    }
    pass(px, 0, 0, color);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

/// Burns `text` into an image at `corner` with a margin of `margin` pixels.
pub fn watermark(img: &mut RgbaImage, text: &str, corner: Corner, scale: u32, opacity: u8, margin: i32) -> Result<(), String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("watermark text is empty".into());
    }
    let (w, h) = img.dimensions();
    let (tw, th) = (text_width(text, scale) as i32, text_height(scale) as i32);
    if tw > w as i32 || th > h as i32 {
        return Err(format!("watermark does not fit: image {w}x{h}, text {tw}x{th}"));
    }
    let (x, y) = match corner {
        Corner::TopLeft => (margin, margin),
        Corner::TopRight => (w as i32 - tw - margin, margin),
        Corner::BottomLeft => (margin, h as i32 - th - margin),
        Corner::BottomRight => (w as i32 - tw - margin, h as i32 - th - margin),
        Corner::Center => ((w as i32 - tw) / 2, (h as i32 - th) / 2),
    };
    let color = [255, 255, 255, opacity];
    let shadow = Some([0, 0, 0, (opacity as u32 * 3 / 4) as u8]);
    draw_text(img.as_mut(), w, h, x.max(0), y.max(0), text, scale, color, shadow);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn glyphs_cover_the_advertised_set() {
        for c in "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ ._-:/!@#+,?=()%&*".chars() {
            assert!(raw(c).is_some(), "missing glyph {c:?}");
            assert!(raw(c.to_ascii_lowercase()).is_some(), "lowercase {c:?}");
        }
        assert_ne!(raw('A').unwrap(), raw('B').unwrap());
        assert_eq!(glyph('\u{2603}'), [0x7F, 0x41, 0x41, 0x41, 0x7F], "unknown draws a box");
        assert_eq!(text_width("", 2), 0);
        assert_eq!(text_width("AB", 1), 11);
        assert_eq!(text_height(3), 21);
    }

    #[test]
    fn text_draws_pixels_and_watermark_lands_in_the_corner() {
        let mut img = RgbaImage::from_pixel(40, 20, Rgba([0, 0, 0, 255]));
        draw_text(img.as_mut(), 40, 20, 0, 0, "I", 1, [255, 0, 0, 255], None);
        assert_eq!(img.get_pixel(2, 3).0, [255, 0, 0, 255]);
        assert_eq!(img.get_pixel(0, 0).0, [0, 0, 0, 255]);

        let mut img = RgbaImage::from_pixel(120, 60, Rgba([10, 20, 30, 255]));
        watermark(&mut img, "WINFORGE", Corner::BottomRight, 1, 200, 4).unwrap();
        let (w, h) = img.dimensions();
        let tw = text_width("WINFORGE", 1) as i32;
        let x0 = w as i32 - tw - 4;
        let mut lit = 0;
        for y in 0..h {
            for x in 0..w {
                let p = img.get_pixel(x, y).0;
                if p[0] as u32 + p[1] as u32 + p[2] as u32 > 120 {
                    assert!(x as i32 >= x0 && y as i32 >= h as i32 - 7 - 4 - 2, "lit pixel outside watermark box at {x},{y}");
                    lit += 1;
                }
            }
        }
        assert!(lit > 20, "watermark drew {lit} pixels");
        assert!(watermark(&mut img, "   ", Corner::Center, 1, 255, 0).is_err());
        assert!(watermark(&mut img, "ÇOK UZUN BIR FILIGRAN METNI SIGMAZ", Corner::Center, 2, 255, 0).is_err());
        // clipping at the edge must not panic
        draw_text(img.as_mut(), 120, 60, 115, 55, "WWW", 3, [255, 255, 255, 255], Some([0, 0, 0, 128]));
    }
}
