//! The JSON path of an offending value.

use std::fmt::{self, Write};

/// One step from a JSON value to a value inside it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PathSegment {
    /// The object member with this name.
    Member(Box<str>),
    /// The array element at this index.
    Index(usize),
}

/// The path of a value, from the line's JSON value (line form) or from the
/// document (pretty form).
///
/// It is displayed as an RFC 9535 JSONPath, such as `$.SubClassOf[1]`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct JsonPath {
    // bounded: at most two segments per nesting level, which is limited.
    segments: Vec<PathSegment>,
}

impl JsonPath {
    /// The path through `inner_first`, which lists the innermost step first.
    pub(crate) fn from_inner_first(mut inner_first: Vec<PathSegment>) -> Self {
        inner_first.reverse();
        Self {
            segments: inner_first,
        }
    }

    /// The steps, outermost first. Empty for the root value.
    #[must_use]
    pub fn segments(&self) -> &[PathSegment] {
        &self.segments
    }
}

impl PathSegment {
    /// Whether `name` can follow a `.` in a JSONPath.
    fn is_shorthand(name: &str) -> bool {
        name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    }
}

impl fmt::Display for PathSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Index(index) => write!(f, "[{index}]"),
            Self::Member(name) if Self::is_shorthand(name) => write!(f, ".{name}"),
            Self::Member(name) => {
                f.write_str("['")?;
                for character in name.chars() {
                    match character {
                        '\'' | '\\' => write!(f, "\\{character}")?,
                        control if u32::from(control) < 0x20 => {
                            write!(f, "\\u{:04x}", u32::from(control))?;
                        }
                        other => f.write_char(other)?,
                    }
                }
                f.write_str("']")
            }
        }
    }
}

impl fmt::Display for JsonPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char('$')?;
        self.segments.iter().try_for_each(|segment| segment.fmt(f))
    }
}
