//! Minimal package manifest (`snake.toml`, D033).
//!
//! Only a `[package]` section with `name` and `entry` string keys is
//! supported. This keeps the format dependency-free and auditable: unknown
//! sections/keys, duplicates, malformed strings, and invalid names are
//! rejected with a `snake.toml:<line>: ...` error rather than ignored.

use std::path::Path;

pub struct Manifest {
    pub name: String,
    pub entry: String,
}

struct ManifestError {
    line: usize,
    message: String,
}

impl ManifestError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

/// Load `snake.toml` from the current directory. Returns `Ok(None)` when the
/// file is absent, `Err` with a line-located message when it is unreadable or
/// invalid.
pub fn load_manifest() -> Result<Option<Manifest>, String> {
    let path = Path::new("snake.toml");
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read `snake.toml`: {error}")),
    };
    parse_manifest(&text)
        .map(Some)
        .map_err(|error| format!("snake.toml:{}: {}", error.line, error.message))
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '#' {
            return &line[..index];
        }
    }
    line
}

fn parse_string(value: &str, line: usize, key: &str) -> Result<String, ManifestError> {
    let mut chars = value.chars();
    if chars.next() != Some('"') {
        return Err(ManifestError::new(
            line,
            format!("`{key}` must be a double-quoted string"),
        ));
    }
    let mut out = String::new();
    let mut closed = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                closed = true;
                break;
            }
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                _ => {
                    return Err(ManifestError::new(
                        line,
                        format!(
                            "unsupported escape in `{key}` (only `\\\"` and `\\\\` are allowed)"
                        ),
                    ));
                }
            },
            other => out.push(other),
        }
    }
    if !closed {
        return Err(ManifestError::new(
            line,
            format!("unterminated string for `{key}`"),
        ));
    }
    if chars.next().is_some() {
        return Err(ManifestError::new(
            line,
            format!("unexpected trailing characters after `{key}` value"),
        ));
    }
    Ok(out)
}

fn parse_manifest(text: &str) -> Result<Manifest, ManifestError> {
    let mut section: Option<String> = None;
    let mut name: Option<String> = None;
    let mut entry: Option<String> = None;

    for (index, raw_line) in text.lines().enumerate() {
        let line = index + 1;
        let trimmed = strip_comment(raw_line).trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('[') {
            if !trimmed.ends_with(']') {
                return Err(ManifestError::new(line, "unterminated section header"));
            }
            let header = trimmed[1..trimmed.len() - 1].trim();
            if header != "package" {
                return Err(ManifestError::new(
                    line,
                    format!("unknown section `[{header}]` (only `[package]` is supported)"),
                ));
            }
            if section.as_deref() == Some("package") {
                return Err(ManifestError::new(line, "duplicate `[package]` section"));
            }
            section = Some("package".to_string());
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            return Err(ManifestError::new(
                line,
                "expected `key = \"value\"` or a `[section]` header",
            ));
        };
        let key = key.trim();
        let value = value.trim();
        if section.as_deref() != Some("package") {
            return Err(ManifestError::new(
                line,
                format!("key `{key}` appears outside the `[package]` section"),
            ));
        }
        match key {
            "name" => {
                if name.is_some() {
                    return Err(ManifestError::new(line, "duplicate key `name`"));
                }
                let parsed = parse_string(value, line, "name")?;
                if parsed.is_empty()
                    || !parsed
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                {
                    return Err(ManifestError::new(
                        line,
                        "`name` must be a non-empty ASCII package name (letters, digits, `_`, `-`)",
                    ));
                }
                name = Some(parsed);
            }
            "entry" => {
                if entry.is_some() {
                    return Err(ManifestError::new(line, "duplicate key `entry`"));
                }
                let parsed = parse_string(value, line, "entry")?;
                if parsed.is_empty() {
                    return Err(ManifestError::new(line, "`entry` must not be empty"));
                }
                entry = Some(parsed);
            }
            other => {
                return Err(ManifestError::new(
                    line,
                    format!("unknown key `{other}` in `[package]` (expected `name` or `entry`)"),
                ));
            }
        }
    }

    let name = name.ok_or_else(|| ManifestError::new(1, "missing `name` in `[package]`"))?;
    let entry = entry.ok_or_else(|| ManifestError::new(1, "missing `entry` in `[package]`"))?;
    Ok(Manifest { name, entry })
}
