//! A small JSON reader and string escaper, enough for table conversion (CSV/TSV <-> JSON).

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn scalar(&self) -> String {
        match self {
            Json::Null => String::new(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n}")
                }
            }
            Json::Str(s) => s.clone(),
            Json::Arr(_) | Json::Obj(_) => serde_min(self),
        }
    }
}

/// Compact JSON text for a nested value that ends up inside a table cell.
fn serde_min(j: &Json) -> String {
    match j {
        Json::Null => "null".into(),
        Json::Bool(b) => b.to_string(),
        Json::Num(n) => format!("{n}"),
        Json::Str(s) => quote(s),
        Json::Arr(a) => format!("[{}]", a.iter().map(serde_min).collect::<Vec<_>>().join(",")),
        Json::Obj(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}:{}", quote(k), serde_min(v))).collect::<Vec<_>>().join(",")),
    }
}

pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct P<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.ws();
        if self.s.get(self.i) != Some(&b'"') {
            return Err("JSON: expected a string".into());
        }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            self.i += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.s.get(self.i).ok_or("JSON: cut escape")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.s.get(self.i..self.i + 4).ok_or("JSON: cut \\u")?).map_err(|_| "JSON: bad \\u")?;
                            let cp = u32::from_str_radix(hex, 16).map_err(|_| "JSON: bad \\u")?;
                            self.i += 4;
                            if (0xD800..0xDC00).contains(&cp) && self.s.get(self.i) == Some(&b'\\') && self.s.get(self.i + 1) == Some(&b'u') {
                                let lo = std::str::from_utf8(self.s.get(self.i + 2..self.i + 6).ok_or("JSON: cut \\u")?).ok().and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or(0);
                                if (0xDC00..0xE000).contains(&lo) {
                                    self.i += 6;
                                    let c = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    out.push(char::from_u32(c).unwrap_or('\u{fffd}'));
                                    continue;
                                }
                            }
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("JSON: unknown escape".into()),
                    }
                }
                _ => {
                    // copy a UTF-8 sequence as is
                    let start = self.i - 1;
                    let len = match c {
                        0x00..=0x7f => 1,
                        0xc0..=0xdf => 2,
                        0xe0..=0xef => 3,
                        _ => 4,
                    };
                    let end = (start + len).min(self.s.len());
                    out.push_str(&String::from_utf8_lossy(&self.s[start..end]));
                    self.i = end;
                }
            }
        }
        Err("JSON: unterminated string".into())
    }
    fn value(&mut self, depth: u32) -> Result<Json, String> {
        if depth > 64 {
            return Err("JSON: nested too deep".into());
        }
        match self.peek().ok_or("JSON: unexpected end")? {
            b'"' => Ok(Json::Str(self.string()?)),
            b'[' => {
                self.i += 1;
                let mut v = Vec::new();
                if self.eat(b']') {
                    return Ok(Json::Arr(v));
                }
                loop {
                    v.push(self.value(depth + 1)?);
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b']') {
                        return Ok(Json::Arr(v));
                    }
                    return Err("JSON: expected , or ]".into());
                }
            }
            b'{' => {
                self.i += 1;
                let mut o = Vec::new();
                if self.eat(b'}') {
                    return Ok(Json::Obj(o));
                }
                loop {
                    let k = self.string()?;
                    if !self.eat(b':') {
                        return Err("JSON: expected :".into());
                    }
                    o.push((k, self.value(depth + 1)?));
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b'}') {
                        return Ok(Json::Obj(o));
                    }
                    return Err("JSON: expected , or }".into());
                }
            }
            b't' if self.s[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(Json::Bool(true))
            }
            b'f' if self.s[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(Json::Bool(false))
            }
            b'n' if self.s[self.i..].starts_with(b"null") => {
                self.i += 4;
                Ok(Json::Null)
            }
            _ => {
                let start = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.i += 1;
                }
                let t = std::str::from_utf8(&self.s[start..self.i]).map_err(|_| "JSON: bad number")?;
                t.parse::<f64>().map(Json::Num).map_err(|_| format!("JSON: bad value near '{t}'"))
            }
        }
    }
}

pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = P { s: text.as_bytes(), i: 0 };
    let v = p.value(0)?;
    p.ws();
    if p.i != p.s.len() {
        return Err("JSON: text after the value".into());
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_objects_arrays_escapes_and_numbers() {
        let j = parse(r#" [{"a": 1, "b": "x\ny\"z", "c": [true, null, 2.5, "A"]}] "#).unwrap();
        let Json::Arr(a) = j else { panic!() };
        let Json::Obj(o) = &a[0] else { panic!() };
        assert_eq!(o[0], ("a".into(), Json::Num(1.0)));
        assert_eq!(o[1].1, Json::Str("x\ny\"z".into()));
        let Json::Arr(c) = &o[2].1 else { panic!() };
        assert_eq!(c[0], Json::Bool(true));
        assert_eq!(c[1], Json::Null);
        assert_eq!(c[3], Json::Str("A".into()));
        assert!(parse("{bad").unwrap_err().starts_with("JSON"));
        assert_eq!(parse("{} x").unwrap_err(), "JSON: text after the value");
    }

    #[test]
    fn escapes_on_write_and_round_trips() {
        let s = "a\"b\\c\nd\te\u{1}";
        let q = quote(s);
        assert_eq!(parse(&q).unwrap(), Json::Str(s.into()));
        assert_eq!(parse("42").unwrap().scalar(), "42");
    }
}
