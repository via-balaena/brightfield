//! JSON atoms: SPEC.md Appendix B §B.3. Integers that every implementation reads exactly
//! (rule `json.integer`), canonical JSON (rule `json.canonical`, RFC 8785), and how a value
//! stored as an f32 is written (rule `json.f32-exact`).
//!
//! The parser here is this crate's own: canonical JSON needs each number's text rounded to the
//! nearest f64 exactly once, which `str::parse::<f64>` does, and it refuses duplicate names
//! and unpaired surrogate escapes, as RFC 8785 requires.

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};

/// The largest magnitude of an integer in JSON, 2^53 − 1 (rule `json.integer`).
pub const MAX_INTEGER: i64 = (1 << 53) - 1;

/// How deep hashed JSON may nest, counting the top-level value as depth 1 (rule
/// `json.canonical`).
pub const MAX_DEPTH: usize = 32;

/// A JSON value as canonical JSON sees it: every number is an f64. A number written as rule
/// `json.integer` defines an integer is kept as `Integer`, so a reader can tell `1` from `1.0`;
/// canonical JSON writes the two the same way.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    Integer(i64),
    String(String),
    Array(Vec<Value>),
    /// Members in the order they were written.
    Object(Vec<(String, Value)>),
}

impl Value {
    /// The number's value, whether it was written as an integer or not.
    #[allow(clippy::cast_precision_loss)]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(x) => Some(*x),
            Self::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }

    /// The members of an object, in the order they were written.
    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Self::Object(members) => Some(members),
            _ => None,
        }
    }

    /// The value of member `name`, if this is an object that has one.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.as_object()?
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }
}

/// Text that isn't JSON, or a value that has no canonical form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonError(pub String);

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for JsonError {}

/// Parses JSON text (RFC 8259) with the limits of rule `json.canonical`: no duplicate member
/// names, no unpaired surrogate escapes, no number that rounds to an infinite f64, and no value
/// nested more than `MAX_DEPTH` deep. Each number becomes the nearest f64, ties to even.
pub fn parse(text: &str) -> Result<Value, JsonError> {
    let mut parser = Parser {
        text,
        bytes: text.as_bytes(),
        pos: 0,
    };
    parser.whitespace();
    let value = parser.value(1)?;
    parser.whitespace();
    if parser.pos != parser.bytes.len() {
        return Err(parser.error("text after the value"));
    }
    Ok(value)
}

struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn error(&self, what: &str) -> JsonError {
        JsonError(format!("{what} at byte {}", self.pos))
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, JsonError> {
        if depth > MAX_DEPTH {
            return Err(self.error(&format!("a value nested more than {MAX_DEPTH} deep")));
        }
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::String),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'n') => self.literal("null", Value::Null),
            _ => Err(self.error("expected a value")),
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> Result<Value, JsonError> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(self.error("expected a value"))
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, JsonError> {
        self.pos += 1;
        self.whitespace();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.whitespace();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.whitespace();
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.error("expected , or ]")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, JsonError> {
        self.pos += 1;
        self.whitespace();
        let mut members = Vec::new();
        let mut names = BTreeSet::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Object(members));
        }
        loop {
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a member name"));
            }
            let name = self.string()?;
            if !names.insert(name.clone()) {
                return Err(self.error(&format!("duplicate member name {name:?}")));
            }
            self.whitespace();
            if self.peek() != Some(b':') {
                return Err(self.error("expected :"));
            }
            self.pos += 1;
            self.whitespace();
            let value = self.value(depth + 1)?;
            members.push((name, value));
            self.whitespace();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                    self.whitespace();
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(members));
                }
                _ => return Err(self.error("expected , or }")),
            }
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            // Runs stop only at ASCII bytes, so each run ends on a character boundary.
            let start = self.pos;
            while let Some(b) = self.peek() {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.pos += 1;
            }
            out.push_str(&self.text[start..self.pos]);
            match self.peek() {
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    out.push(self.escape()?);
                }
                Some(_) => return Err(self.error("a control character in a string")),
                None => return Err(self.error("a string with no closing quote")),
            }
        }
    }

    fn escape(&mut self) -> Result<char, JsonError> {
        let c = match self.peek() {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{8}',
            Some(b'f') => '\u{c}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => {
                self.pos += 1;
                return self.unicode_escape();
            }
            _ => return Err(self.error("an unknown escape")),
        };
        self.pos += 1;
        Ok(c)
    }

    /// After `\u`: one code point, or a surrogate pair written as two escapes.
    fn unicode_escape(&mut self) -> Result<char, JsonError> {
        let unpaired = |p: &Self| Err(p.error("an unpaired surrogate escape"));
        let first = self.hex4()?;
        let code = match first {
            0xD800..=0xDBFF => {
                if !self.bytes[self.pos..].starts_with(b"\\u") {
                    return unpaired(self);
                }
                self.pos += 2;
                let second = self.hex4()?;
                if !(0xDC00..=0xDFFF).contains(&second) {
                    return unpaired(self);
                }
                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
            }
            0xDC00..=0xDFFF => return unpaired(self),
            _ => first,
        };
        Ok(char::from_u32(code).expect("not a surrogate, and at most 0x10FFFF"))
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = self
                .peek()
                .and_then(|b| char::from(b).to_digit(16))
                .ok_or_else(|| self.error("expected four hex digits"))?;
            code = code * 16 + digit;
            self.pos += 1;
        }
        Ok(code)
    }

    fn digits(&mut self) -> Result<(), JsonError> {
        if !matches!(self.peek(), Some(b'0'..=b'9')) {
            return Err(self.error("expected a digit"));
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        Ok(())
    }

    fn number(&mut self) -> Result<Value, JsonError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        if self.peek() == Some(b'0') {
            self.pos += 1;
        } else {
            self.digits()?;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            self.digits()?;
        }
        // RFC 8259's number grammar is a subset of what `f64::from_str` reads, and it rounds
        // to the nearest f64.
        let x: f64 = self.text[start..self.pos]
            .parse()
            .map_err(|_| self.error("a number"))?;
        if !x.is_finite() {
            return Err(self.error("a number that rounds to an infinite f64"));
        }
        Ok(integer(&self.text[start..self.pos]).map_or(Value::Number(x), Value::Integer))
    }
}

/// The canonical form of `value` (rule `json.canonical`, RFC 8785): no whitespace, members
/// sorted by the UTF-16 code units of their names, strings and numbers as ECMAScript's
/// `JSON.stringify` writes them.
pub fn canonical(value: &Value) -> Result<String, JsonError> {
    let mut out = String::new();
    write_value(value, 1, &mut out)?;
    Ok(out)
}

/// `canonical(&parse(text)?)`.
pub fn canonicalize(text: &str) -> Result<String, JsonError> {
    canonical(&parse(text)?)
}

fn write_value(value: &Value, depth: usize, out: &mut String) -> Result<(), JsonError> {
    if depth > MAX_DEPTH {
        return Err(JsonError(format!(
            "a value nested more than {MAX_DEPTH} deep"
        )));
    }
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(x) => {
            out.push_str(&number(*x).ok_or_else(|| JsonError(format!("{x} has no JSON form")))?)
        }
        // At most 2^53 − 1 in magnitude, so the f64 is exact.
        #[allow(clippy::cast_precision_loss)]
        Value::Integer(i) => out.push_str(&number(*i as f64).expect("an integer is finite")),
        Value::String(s) => write_string(s, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(item, depth + 1, out)?;
            }
            out.push(']');
        }
        Value::Object(members) => {
            let mut sorted: Vec<&(String, Value)> = members.iter().collect();
            sorted.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            if let Some(pair) = sorted.windows(2).find(|w| w[0].0 == w[1].0) {
                return Err(JsonError(format!("duplicate member name {:?}", pair[0].0)));
            }
            out.push('{');
            for (i, (name, item)) in sorted.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(name, out);
                out.push(':');
                write_value(item, depth + 1, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

/// A string as ECMAScript's `JSON.stringify` writes it, for strings without unpaired
/// surrogates, which a Rust `str` can't hold.
fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("writing to a String");
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A finite f64 as ECMAScript's `Number::toString` writes it, which RFC 8785 uses; `None`
/// for NaN and the infinities.
pub fn number(x: f64) -> Option<String> {
    if !x.is_finite() {
        return None;
    }
    if x == 0.0 {
        return Some("0".to_owned()); // -0 as well
    }
    let (digits, n) = shortest_digits(x.abs());
    let digits = digits.as_str();
    let k = digits.len() as i64;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        let (int, frac) = digits.split_at(n as usize);
        format!("{int}.{frac}")
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        let (first, rest) = digits.split_at(1);
        if rest.is_empty() {
            format!("{first}e{sign}{}", e.abs())
        } else {
            format!("{first}.{rest}e{sign}{}", e.abs())
        }
    };
    Some(if x < 0.0 { format!("-{body}") } else { body })
}

/// The digits of `{:e}` or `{:.Ne}` output, without trailing zeros, and `n` such that the
/// number is 0.d₁d₂…d_k × 10^n.
fn split_scientific(text: &str) -> (String, i64) {
    let (mantissa, exponent) = text.split_once('e').expect("`{:e}` writes an exponent");
    let digits: String = mantissa.chars().filter(|&c| c != '.').collect();
    let n = exponent
        .parse::<i64>()
        .expect("`{:e}` writes an integer exponent")
        + 1;
    (digits.trim_end_matches('0').to_owned(), n)
}

/// The digits ECMAScript's `Number::toString` chooses for `x > 0`: the fewest that read back
/// as `x`, the nearest to `x` among those, and the even one when two are equally near.
///
/// It takes the digits `{:e}` writes and changes them only at an exact tie, where `{:e}`
/// doesn't always choose the even one: the `tie-*`, `f32-tie-*` and `needs-17-digits` vectors
/// in formats/testdata/json/format-number.json fail without the change. At a tie, `x` lies
/// halfway between two k-digit decimals, so its exact decimal expansion has k + 1 digits and
/// ends in 5.
fn shortest_digits(x: f64) -> (String, i64) {
    let (digits, n) = split_scientific(&format!("{x:e}"));
    // Exact: an f64 has at most 767 significant digits.
    let (exact, exact_n) = split_scientific(&format!("{x:.800e}"));
    let k = digits.len();
    if exact.len() != k + 1 || !exact.ends_with('5') {
        return (digits, n);
    }
    let lower = exact[..k].to_owned();
    let mut upper = lower.clone().into_bytes();
    let mut carry = true;
    for d in upper.iter_mut().rev() {
        if *d == b'9' {
            *d = b'0';
        } else {
            *d += 1;
            carry = false;
            break;
        }
    }
    let mut candidates = vec![lower];
    if !carry {
        candidates.push(String::from_utf8(upper).expect("ASCII digits"));
    }
    let even = candidates.into_iter().find(|s| {
        let last = s.as_bytes()[k - 1] - b'0';
        last.is_multiple_of(2) && format!("0.{s}e{exact_n}").parse::<f64>() == Ok(x)
    });
    match even {
        Some(s) => (s.trim_end_matches('0').to_owned(), exact_n),
        None => (digits, n),
    }
}

/// An f32 as canonical JSON writes it: its exact f64 value (rule `json.f32-exact`).
pub fn number_f32(x: f32) -> Option<String> {
    number(f64::from(x))
}

/// The value of `text` when it is exactly an integer as rule `json.integer` defines one: ASCII
/// digits with no leading zero, an optional minus sign but not on zero, no fraction, no
/// exponent, and a magnitude of at most `MAX_INTEGER`.
pub fn integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let well_formed = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
        && text != "-0";
    if !well_formed {
        return None;
    }
    let value: i64 = text.parse().ok()?;
    (value.unsigned_abs() <= MAX_INTEGER.unsigned_abs()).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_say_what_and_where() {
        assert_eq!(
            parse(r#"{"a":1,"a":2}"#).unwrap_err().to_string(),
            "duplicate member name \"a\" at byte 10"
        );
        assert_eq!(
            parse(r#""\ud800""#).unwrap_err().to_string(),
            "an unpaired surrogate escape at byte 7"
        );
        assert_eq!(
            parse("1e400").unwrap_err().to_string(),
            "a number that rounds to an infinite f64 at byte 5"
        );
    }

    #[test]
    fn a_value_built_in_code_gets_the_same_checks_as_parsed_text() {
        let duplicate = Value::Object(vec![("a".into(), Value::Null), ("a".into(), Value::Null)]);
        assert!(canonical(&duplicate).is_err());
        assert!(canonical(&Value::Number(f64::NAN)).is_err());
        let mut deep = Value::Null;
        for _ in 0..MAX_DEPTH {
            deep = Value::Array(vec![deep]);
        }
        assert!(canonical(&deep).is_err());
    }
}
