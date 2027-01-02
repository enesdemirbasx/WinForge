//! Byte-level text codecs: character encodings, Base64 and hexadecimal dumps.

pub const ENCODINGS: &[&str] = &["utf8", "utf8bom", "utf16le", "utf16be", "cp1252"];

const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}',
    '\u{8D}', '\u{17D}', '\u{8F}', '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2DC}', '\u{2122}', '\u{161}',
    '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}', '\u{178}',
];

/// Decodes text bytes: BOM-marked UTF-8/UTF-16, then strict UTF-8, then Windows-1252.
pub fn decode(bytes: &[u8]) -> (String, &'static str) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (String::from_utf8_lossy(rest).into_owned(), "utf8");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let u: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return (String::from_utf16_lossy(&u), "utf16le");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let u: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return (String::from_utf16_lossy(&u), "utf16be");
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => (s.to_string(), "utf8"),
        Err(_) => (
            bytes.iter().map(|&b| if (0x80..0xA0).contains(&b) { CP1252_HIGH[(b - 0x80) as usize] } else { b as char }).collect(),
            "cp1252",
        ),
    }
}

/// Encodes text to the named encoding; unknown names fall back to UTF-8.
pub fn encode(text: &str, enc: &str) -> Vec<u8> {
    match enc.to_ascii_lowercase().as_str() {
        "utf8bom" => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend_from_slice(text.as_bytes());
            v
        }
        "utf16le" | "utf16be" => {
            let le = enc.eq_ignore_ascii_case("utf16le");
            let mut v = Vec::with_capacity(text.len() * 2 + 2);
            v.extend_from_slice(if le { &[0xFF, 0xFE] } else { &[0xFE, 0xFF] });
            for u in text.encode_utf16() {
                v.extend_from_slice(&if le { u.to_le_bytes() } else { u.to_be_bytes() });
            }
            v
        }
        "cp1252" => text
            .chars()
            .map(|c| {
                let u = c as u32;
                if u < 0x80 || (0xA0..=0xFF).contains(&u) {
                    u as u8
                } else {
                    CP1252_HIGH.iter().position(|&x| x == c).map(|i| 0x80 + i as u8).unwrap_or(b'?')
                }
            })
            .collect(),
        _ => text.as_bytes().to_vec(),
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut raw = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = ((c[0] as u32) << 16) | ((c.get(1).copied().unwrap_or(0) as u32) << 8) | c.get(2).copied().unwrap_or(0) as u32;
        raw.push(B64[(n >> 18) as usize & 63] as char);
        raw.push(B64[(n >> 12) as usize & 63] as char);
        raw.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        raw.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    let mut out = String::with_capacity(raw.len() + raw.len() / 76);
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && i % 76 == 0 {
            out.push_str("\r\n");
        }
        out.push(ch);
    }
    out.push_str("\r\n");
    out
}

#[cfg(test)]
pub fn b64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut buf = 0u32;
    let mut bits = 0u32;
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b' ' | b'\r' | b'\n' | b'\t' => continue,
            _ => return Err(format!("Base64: unexpected character '{}'", c as char)),
        };
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Ok(out)
}

/// Classic `offset  16 bytes  ascii` dump.
pub fn hex_dump(data: &[u8]) -> String {
    let mut out = String::new();
    for (i, chunk) in data.chunks(16).enumerate() {
        out.push_str(&format!("{:08x}  ", i * 16));
        for j in 0..16 {
            if j == 8 {
                out.push(' ');
            }
            match chunk.get(j) {
                Some(b) => out.push_str(&format!("{b:02x} ")),
                None => out.push_str("   "),
            }
        }
        out.push_str(" |");
        for &b in chunk {
            out.push(if (0x20..0x7f).contains(&b) { b as char } else { '.' });
        }
        out.push_str("|\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodings_round_trip_and_detect_boms() {
        let s = "Merhaba dünya — ğüşıöç €";
        let cp1252_safe = "Merhaba dünya — üöç €";
        for e in ENCODINGS {
            if *e == "cp1252" {
                continue;
            }
            let b = encode(s, e);
            let (back, _) = decode(&b);
            assert_eq!(back, s, "encoding {e}");
        }
        assert_eq!(decode(&encode(cp1252_safe, "cp1252")).0, cp1252_safe);
        assert_eq!(encode("ğ", "cp1252"), vec![b'?']);
        assert_eq!(encode("ı", "cp1252"), vec![b'?']);
        assert_eq!(decode(b"plain").1, "utf8");
        assert_eq!(decode(&[0x63, 0x61, 0x66, 0xE9]).0, "café");
        assert_eq!(decode(&encode("x", "utf16le")).1, "utf16le");
        assert_eq!(encode("é", "cp1252"), vec![0xE9]);
        assert_eq!(encode("€", "cp1252"), vec![0x80]);
        assert_eq!(decode(&[0xFF, 0xFE, 0x41, 0x00]).0, "A");
        assert_eq!(decode(&[0xEF, 0xBB, 0xBF, 0x41]).0, "A");
    }

    #[test]
    fn base64_and_hex_round_trip() {
        let data: Vec<u8> = (0u8..=255).collect();
        let b = b64_encode(&data);
        assert!(b.lines().all(|l| l.len() <= 76));
        assert_eq!(b64_decode(&b).unwrap(), data);
        assert_eq!(b64_encode(b"Man"), "TWFu\r\n");
        assert_eq!(b64_decode("TWFu").unwrap(), b"Man");
        assert!(b64_decode("TW!u").is_err());
        let d = hex_dump(b"Hello, world!\n");
        assert!(d.starts_with("00000000  48 65 6c 6c 6f 2c 20 77  6f 72 6c 64 21 0a"));
        assert!(d.contains("|Hello, world!.|"));
    }
}
