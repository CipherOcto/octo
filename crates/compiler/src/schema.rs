//! Canonical schema/wire encoding and deterministic content digests (D377).
//!
//! One versioned encoding is shared by interface artifacts, future cache keys,
//! expansion manifests, and `octo-dev` dumps. Records preserve explicit field
//! order (callers own canonical ordering/tag order); strings and byte strings
//! use length prefixes so separators inside values never create ambiguity.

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
}
