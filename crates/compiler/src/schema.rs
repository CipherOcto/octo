//! Canonical schema/wire encoding and deterministic content digests (D377).
//!
//! One versioned encoding is shared by interface artifacts, cache keys,
//! expansion manifests, and `octo-dev` dumps. Records preserve explicit field
//! order (callers own canonical ordering/tag order); strings and byte strings
//! use length prefixes so separators inside values never create ambiguity.
//! Strict decoding (D472) rejects malformed, truncated, or trailing input so
//! cached artifacts can be validated against the canonical wire format.

use std::fmt::Write as _;

/// Version string for the canonical record/list/text encoding.
pub const CANONICAL_ENCODING_VERSION: &str = "octo-canonical-v1";

/// One canonical schema value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonicalValue {
    Int(i64),
    Bool(bool),
    Text(String),
    Bytes(Vec<u8>),
    List(Vec<CanonicalValue>),
    Record(Vec<(String, CanonicalValue)>),
}

impl CanonicalValue {
    /// Build a record value from ordered fields.
    pub fn record(fields: impl IntoIterator<Item = (impl Into<String>, CanonicalValue)>) -> Self {
        CanonicalValue::Record(
            fields
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
        )
    }

    /// Encode deterministically into the canonical text form.
    pub fn encode(&self) -> String {
        let mut out = String::new();
        self.encode_into(&mut out);
        out
    }

    fn encode_into(&self, out: &mut String) {
        match self {
            CanonicalValue::Int(value) => {
                let _ = write!(out, "i:{value};");
            }
            CanonicalValue::Bool(value) => {
                out.push_str(if *value { "b:1;" } else { "b:0;" });
            }
            CanonicalValue::Text(value) => {
                let _ = write!(out, "s:{}:{};", value.len(), value);
            }
            CanonicalValue::Bytes(value) => {
                let _ = write!(out, "x:{}:", value.len());
                for byte in value {
                    let _ = write!(out, "{byte:02x}");
                }
                out.push(';');
            }
            CanonicalValue::List(values) => {
                let _ = write!(out, "l:{}:[", values.len());
                for value in values {
                    value.encode_into(out);
                }
                out.push(']');
            }
            CanonicalValue::Record(fields) => {
                let _ = write!(out, "r:{}:{{", fields.len());
                for (name, value) in fields {
                    let _ = write!(out, "f:{}:{}=", name.len(), name);
                    value.encode_into(out);
                }
                out.push('}');
            }
        }
    }
}

/// Versioned canonical record with a deterministic digest helper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalRecord {
    pub version: String,
    pub fields: Vec<(String, CanonicalValue)>,
}

impl CanonicalRecord {
    pub fn new(
        version: impl Into<String>,
        fields: impl IntoIterator<Item = (impl Into<String>, CanonicalValue)>,
    ) -> Self {
        CanonicalRecord {
            version: version.into(),
            fields: fields
                .into_iter()
                .map(|(name, value)| (name.into(), value))
                .collect(),
        }
    }

    /// Encode the version header followed by the field record.
    pub fn encode(&self) -> String {
        let mut out = String::new();
        let _ = write!(out, "v:{}:{};", self.version.len(), self.version);
        CanonicalValue::Record(self.fields.clone()).encode_into(&mut out);
        out
    }

    pub fn digest_128(&self) -> u128 {
        canonical_digest_128(self.encode().as_bytes())
    }

    pub fn digest_hex(&self) -> String {
        format!("{:032x}", self.digest_128())
    }
}

/// Deterministic decoding failure for canonical values and records (D472).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalDecodeError {
    pub offset: usize,
    pub message: String,
}

impl CanonicalDecodeError {
    pub fn render(&self) -> String {
        format!(
            "canonical decode error at byte {}: {}",
            self.offset, self.message
        )
    }
}

impl std::fmt::Display for CanonicalDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render())
    }
}

impl std::error::Error for CanonicalDecodeError {}

impl CanonicalValue {
    /// Strictly decode one canonical value; trailing bytes are rejected (D472).
    pub fn decode(text: &str) -> Result<Self, CanonicalDecodeError> {
        let mut decoder = CanonicalDecoder::new(text);
        let value = decoder.parse_value()?;
        decoder.finish("value")?;
        Ok(value)
    }
}

impl CanonicalRecord {
    /// Strictly decode a versioned canonical record; trailing bytes are
    /// rejected (D472).
    pub fn decode(text: &str) -> Result<Self, CanonicalDecodeError> {
        let mut decoder = CanonicalDecoder::new(text);
        decoder.bump(b'v')?;
        decoder.bump(b':')?;
        let version = decoder.parse_text_bytes("version length")?;
        decoder.bump(b';')?;
        let value = decoder.parse_value()?;
        let CanonicalValue::Record(fields) = value else {
            return Err(CanonicalDecodeError {
                offset: decoder.pos,
                message: "record header must be followed by a record value".to_string(),
            });
        };
        decoder.finish("record")?;
        Ok(CanonicalRecord { version, fields })
    }
}

struct CanonicalDecoder<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> CanonicalDecoder<'a> {
    fn new(text: &'a str) -> Self {
        CanonicalDecoder {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self, expected: u8) -> Result<(), CanonicalDecodeError> {
        match self.peek() {
            Some(byte) if byte == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(byte) => Err(CanonicalDecodeError {
                offset: self.pos,
                message: format!("expected `{}`, found `{}`", expected as char, byte as char),
            }),
            None => Err(CanonicalDecodeError {
                offset: self.pos,
                message: format!("expected `{}`, found end of input", expected as char),
            }),
        }
    }

    fn finish(&self, what: &str) -> Result<(), CanonicalDecodeError> {
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(CanonicalDecodeError {
                offset: self.pos,
                message: format!("trailing bytes after canonical {what}"),
            })
        }
    }

    fn parse_usize(&mut self, what: &str) -> Result<usize, CanonicalDecodeError> {
        let start = self.pos;
        while let Some(byte) = self.peek() {
            if byte.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(CanonicalDecodeError {
                offset: start,
                message: format!("expected {what} digits"),
            });
        }
        let digits = std::str::from_utf8(&self.bytes[start..self.pos]).expect("ascii digits");
        digits.parse::<usize>().map_err(|_| CanonicalDecodeError {
            offset: start,
            message: format!("{what} overflows usize"),
        })
    }

    fn parse_int(&mut self) -> Result<i64, CanonicalDecodeError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let digits_start = self.pos;
        while let Some(byte) = self.peek() {
            if byte.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == digits_start {
            return Err(CanonicalDecodeError {
                offset: start,
                message: "expected integer digits".to_string(),
            });
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).expect("ascii integer");
        text.parse::<i64>().map_err(|_| CanonicalDecodeError {
            offset: start,
            message: format!("invalid integer `{text}`"),
        })
    }

    fn parse_text_bytes(&mut self, what: &str) -> Result<String, CanonicalDecodeError> {
        let len = self.parse_usize(what)?;
        self.bump(b':')?;
        let start = self.pos;
        let end = start.checked_add(len).ok_or_else(|| CanonicalDecodeError {
            offset: start,
            message: format!("{what} overflows input"),
        })?;
        if end > self.bytes.len() {
            return Err(CanonicalDecodeError {
                offset: start,
                message: format!("{what} {len} exceeds remaining input"),
            });
        }
        let slice = &self.bytes[start..end];
        self.pos = end;
        String::from_utf8(slice.to_vec()).map_err(|_| CanonicalDecodeError {
            offset: start,
            message: "text is not valid UTF-8".to_string(),
        })
    }

    fn parse_bytes(&mut self) -> Result<Vec<u8>, CanonicalDecodeError> {
        let len = self.parse_usize("bytes length")?;
        self.bump(b':')?;
        let needed = len.checked_mul(2).ok_or_else(|| CanonicalDecodeError {
            offset: self.pos,
            message: "bytes length overflows input".to_string(),
        })?;
        let end = self
            .pos
            .checked_add(needed)
            .ok_or_else(|| CanonicalDecodeError {
                offset: self.pos,
                message: "bytes length overflows input".to_string(),
            })?;
        if end > self.bytes.len() {
            return Err(CanonicalDecodeError {
                offset: self.pos,
                message: format!("bytes length {len} exceeds remaining input"),
            });
        }
        let mut out = Vec::with_capacity(len);
        for index in 0..len {
            let hi_pos = self.pos + index * 2;
            let hi = hex_nibble(self.bytes[hi_pos]);
            let lo = hex_nibble(self.bytes[hi_pos + 1]);
            let (Some(hi), Some(lo)) = (hi, lo) else {
                return Err(CanonicalDecodeError {
                    offset: hi_pos,
                    message: "invalid hex byte".to_string(),
                });
            };
            out.push((hi << 4) | lo);
        }
        self.pos = end;
        self.bump(b';')?;
        Ok(out)
    }

    fn parse_value(&mut self) -> Result<CanonicalValue, CanonicalDecodeError> {
        let tag = self.peek().ok_or_else(|| CanonicalDecodeError {
            offset: self.pos,
            message: "expected canonical value tag, found end of input".to_string(),
        })?;
        match tag {
            b'i' => {
                self.pos += 1;
                self.bump(b':')?;
                let value = self.parse_int()?;
                self.bump(b';')?;
                Ok(CanonicalValue::Int(value))
            }
            b'b' => {
                self.pos += 1;
                self.bump(b':')?;
                let value = match self.peek() {
                    Some(b'0') => false,
                    Some(b'1') => true,
                    Some(byte) => {
                        return Err(CanonicalDecodeError {
                            offset: self.pos,
                            message: format!("expected `0` or `1`, found `{}`", byte as char),
                        });
                    }
                    None => {
                        return Err(CanonicalDecodeError {
                            offset: self.pos,
                            message: "expected `0` or `1`, found end of input".to_string(),
                        });
                    }
                };
                self.pos += 1;
                self.bump(b';')?;
                Ok(CanonicalValue::Bool(value))
            }
            b's' => {
                self.pos += 1;
                self.bump(b':')?;
                let value = self.parse_text_bytes("text length")?;
                self.bump(b';')?;
                Ok(CanonicalValue::Text(value))
            }
            b'x' => {
                self.pos += 1;
                self.bump(b':')?;
                let value = self.parse_bytes()?;
                Ok(CanonicalValue::Bytes(value))
            }
            b'l' => {
                self.pos += 1;
                self.bump(b':')?;
                let count = self.parse_usize("list length")?;
                self.bump(b':')?;
                self.bump(b'[')?;
                let mut values = Vec::with_capacity(count.min(1024));
                for _ in 0..count {
                    values.push(self.parse_value()?);
                }
                self.bump(b']')?;
                Ok(CanonicalValue::List(values))
            }
            b'r' => {
                self.pos += 1;
                self.bump(b':')?;
                let count = self.parse_usize("record field count")?;
                self.bump(b':')?;
                self.bump(b'{')?;
                let mut fields = Vec::with_capacity(count.min(1024));
                for _ in 0..count {
                    self.bump(b'f')?;
                    self.bump(b':')?;
                    let name = self.parse_text_bytes("field name length")?;
                    self.bump(b'=')?;
                    let value = self.parse_value()?;
                    fields.push((name, value));
                }
                self.bump(b'}')?;
                Ok(CanonicalValue::Record(fields))
            }
            other => Err(CanonicalDecodeError {
                offset: self.pos,
                message: format!("unknown canonical value tag `{}`", other as char),
            }),
        }
    }
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// Deterministic 128-bit FNV-1a digest for canonical artifacts (cache key
/// material only, not a security boundary; no third-party dependencies).
pub fn canonical_digest_128(bytes: &[u8]) -> u128 {
    let mut hash: u128 = 0x6c62272e07bb014262b821756295c58d;
    for &byte in bytes {
        hash ^= byte as u128;
        hash = hash.wrapping_mul(0x0000000001000000000000000000013b);
    }
    hash
}

/// Lowercase zero-padded 32-hex-digit digest.
pub fn canonical_digest_hex(bytes: &[u8]) -> String {
    format!("{:032x}", canonical_digest_128(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_values_deterministically_and_distinguishes_separators() {
        let record = CanonicalRecord::new(
            CANONICAL_ENCODING_VERSION,
            [
                ("name", CanonicalValue::Text("a:b;c".to_string())),
                ("ok", CanonicalValue::Bool(true)),
                ("n", CanonicalValue::Int(-7)),
                ("raw", CanonicalValue::Bytes(vec![0, 255])),
                (
                    "list",
                    CanonicalValue::List(vec![CanonicalValue::Text("x".to_string())]),
                ),
            ],
        );
        let encoded = record.encode();
        assert_eq!(encoded, record.encode());
        assert!(encoded.contains("s:5:a:b;c;"));
        assert!(encoded.contains("x:2:00ff;"));
        assert_eq!(record.digest_hex().len(), 32);
        let other = CanonicalRecord::new(
            CANONICAL_ENCODING_VERSION,
            [
                ("name", CanonicalValue::Text("a:b".to_string())),
                ("suffix", CanonicalValue::Text("c".to_string())),
            ],
        );
        assert_ne!(record.encode(), other.encode());
        assert_ne!(record.digest_128(), other.digest_128());
    }

    #[test]
    fn preserves_field_order_and_has_stable_empty_digest() {
        let first = CanonicalRecord::new(
            "v1",
            [("a", CanonicalValue::Int(1)), ("b", CanonicalValue::Int(2))],
        );
        let second = CanonicalRecord::new(
            "v1",
            [("b", CanonicalValue::Int(2)), ("a", CanonicalValue::Int(1))],
        );
        assert_ne!(first.encode(), second.encode());
        assert_eq!(
            canonical_digest_128(&[]),
            0x6c62272e07bb014262b821756295c58d
        );
        assert_eq!(canonical_digest_128(b"abc"), canonical_digest_128(b"abc"));
    }

    #[test]
    fn decodes_canonical_values_and_records_after_encoding() {
        let record = CanonicalRecord::new(
            CANONICAL_ENCODING_VERSION,
            [
                ("name", CanonicalValue::Text("caf\u{e9}:x;".to_string())),
                ("raw", CanonicalValue::Bytes(vec![0, 1, 254, 255])),
                ("neg", CanonicalValue::Int(-9223372036854775808)),
                ("ok", CanonicalValue::Bool(false)),
                (
                    "list",
                    CanonicalValue::List(vec![
                        CanonicalValue::Int(0),
                        CanonicalValue::Text(String::new()),
                        CanonicalValue::List(Vec::new()),
                        CanonicalValue::Record(Vec::new()),
                    ]),
                ),
                (
                    "nested",
                    CanonicalValue::record([("inner", CanonicalValue::Bool(true))]),
                ),
            ],
        );
        let encoded = record.encode();
        let decoded = CanonicalRecord::decode(&encoded).expect("record decodes");
        assert_eq!(decoded, record);
        assert_eq!(decoded.encode(), encoded);
        for value in [
            CanonicalValue::Int(-7),
            CanonicalValue::Bool(true),
            CanonicalValue::Bytes(vec![255, 0]),
            CanonicalValue::List(vec![CanonicalValue::Bool(false)]),
            CanonicalValue::record([("k", CanonicalValue::Int(1))]),
        ] {
            let text = value.encode();
            assert_eq!(CanonicalValue::decode(&text).expect("value decodes"), value);
        }
    }

    #[test]
    fn rejects_malformed_canonical_input_deterministically() {
        let cases = [
            ("", "expected canonical value tag"),
            (
                "v:3:abc;l:0:[]",
                "record header must be followed by a record value",
            ),
            (
                "v:1:x;i:0;",
                "record header must be followed by a record value",
            ),
            ("v:1:x;r:0:{}junk", "trailing bytes after canonical record"),
            ("i-1;", "expected `:`, found `-`"),
            ("i:12", "expected `;`, found end of input"),
            ("i:-;", "expected integer digits"),
            ("i:999999999999999999999999;", "invalid integer"),
            ("b:2;", "expected `0` or `1`"),
            ("s:1:\u{e9};", "text is not valid UTF-8"),
            ("s:5:ab;", "text length 5 exceeds remaining input"),
            ("x:1:zz;", "invalid hex byte"),
            ("x:0:0;", "expected `;`, found `0`"),
            ("l:2:[i:1;]", "unknown canonical value tag `]`"),
            ("l:1:[i:1;]trail", "trailing bytes after canonical value"),
            ("r:1:{f:1:k=i:1;", "expected `}`, found end of input"),
            ("q:0;", "unknown canonical value tag `q`"),
            (
                "v:1:x;l:0:[]",
                "record header must be followed by a record value",
            ),
        ];
        for (text, expected) in cases {
            let result = if text.starts_with('v') {
                CanonicalRecord::decode(text).map(|_| ())
            } else {
                CanonicalValue::decode(text).map(|_| ())
            };
            let error = result.expect_err("input is rejected");
            let rendered = error.render();
            assert!(
                rendered.contains("canonical decode error at byte"),
                "{text}: {rendered}"
            );
            assert!(
                rendered.contains(expected),
                "{text}: expected `{expected}` in `{rendered}`"
            );
        }
    }
}
