//! JSON string tokens.

use std::borrow::Cow;

use super::{Fault, Parsed};
use crate::{EncodingFault, JsonFault};

/// A string token found in a text.
pub(super) struct StringToken<'a> {
    pub(super) value: Cow<'a, str>,
    /// The offset after the closing quote.
    pub(super) end: usize,
}

/// Why a string token could not be read.
pub(super) enum StringFault {
    /// The text ends inside the string.
    Unterminated,
    Invalid(Box<Fault>),
}

impl From<Box<Fault>> for StringFault {
    fn from(fault: Box<Fault>) -> Self {
        Self::Invalid(fault)
    }
}

/// Whether a string's body stops being copied verbatim at `byte`.
fn is_special(byte: u8) -> bool {
    matches!(byte, b'"' | b'\\' | 0..=0x1f)
}

impl<'a> StringToken<'a> {
    /// Read the string whose opening quote is at `start`. Without escapes the
    /// value borrows from `text`.
    pub(super) fn read(text: &'a str, start: usize) -> Result<Self, StringFault> {
        let bytes = text.as_bytes();
        let body = start + 1;
        let run = Self::run(bytes, body)?;
        if bytes[run] == b'"' {
            return Ok(Self {
                value: Cow::Borrowed(&text[body..run]),
                end: run + 1,
            });
        }
        let mut decoded = String::with_capacity(run - body + 16);
        let mut from = body;
        let mut at = run;
        loop {
            decoded.push_str(&text[from..at]);
            match bytes[at] {
                b'"' => {
                    return Ok(Self {
                        value: Cow::Owned(decoded),
                        end: at + 1,
                    });
                }
                b'\\' => from = Escape { bytes, at }.decode(&mut decoded)?,
                _ => return Err(Fault::new(at, JsonFault::ControlCharacter).into()),
            }
            at = Self::run(bytes, from)?;
        }
    }

    /// The offset of the next byte that is not copied verbatim.
    fn run(bytes: &[u8], from: usize) -> Result<usize, StringFault> {
        bytes
            .get(from..)
            .and_then(|rest| rest.iter().position(|&byte| is_special(byte)))
            .map(|length| from + length)
            .ok_or(StringFault::Unterminated)
    }
}

/// An escape sequence whose backslash is at `at`.
struct Escape<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Escape<'_> {
    /// Append the escaped character and return the offset after the escape.
    fn decode(&self, decoded: &mut String) -> Result<usize, StringFault> {
        let kind = self
            .bytes
            .get(self.at + 1)
            .ok_or(StringFault::Unterminated)?;
        let character = match kind {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => return self.unicode(decoded),
            _ => return Err(self.fault(JsonFault::InvalidEscape)),
        };
        decoded.push(character);
        Ok(self.at + 2)
    }

    fn unicode(&self, decoded: &mut String) -> Result<usize, StringFault> {
        let first = self.code_unit(self.at + 2)?;
        let (scalar, end) = match first {
            0xD800..=0xDBFF => {
                let low = self.at + 6;
                let follows = match (self.bytes.get(low), self.bytes.get(low + 1)) {
                    (None, _) | (Some(b'\\'), None) => return Err(StringFault::Unterminated),
                    (Some(b'\\'), Some(b'u')) => self.code_unit(low + 2)?,
                    _ => 0,
                };
                if !(0xDC00..=0xDFFF).contains(&follows) {
                    return Err(self.lone_surrogate());
                }
                let scalar = 0x10000 + ((first - 0xD800) << 10) + (follows - 0xDC00);
                (scalar, low + 6)
            }
            _ => (first, self.at + 6),
        };
        decoded.push(char::from_u32(scalar).ok_or_else(|| self.lone_surrogate())?);
        Ok(end)
    }

    /// The four hexadecimal digits at `from`.
    fn code_unit(&self, from: usize) -> Result<u32, StringFault> {
        let mut unit = 0;
        for offset in from..from + 4 {
            let digit = *self.bytes.get(offset).ok_or(StringFault::Unterminated)?;
            let value = char::from(digit)
                .to_digit(16)
                .ok_or_else(|| self.fault(JsonFault::InvalidEscape))?;
            unit = unit * 16 + value;
        }
        Ok(unit)
    }

    fn lone_surrogate(&self) -> StringFault {
        Fault::new(self.at, EncodingFault::LoneSurrogate).into()
    }

    fn fault(&self, fault: JsonFault) -> StringFault {
        Fault::new(self.at, fault).into()
    }
}

/// The value of a whole string token, quotes included.
pub(super) fn whole(text: &str) -> Parsed<Option<Cow<'_, str>>> {
    match StringToken::read(text, 0) {
        Ok(token) => Ok(Some(token.value)),
        Err(StringFault::Unterminated) => Ok(None),
        Err(StringFault::Invalid(fault)) => Err(fault),
    }
}
