//! A cursor over one complete piece of JSON text.

use std::borrow::Cow;

use super::{
    Fault, Parsed, WithinPath,
    string::{StringFault, StringToken},
};
use crate::{
    ArgumentFault, EncodingFault, ErrorKind, ForbiddenValue, JsonFault, LimitKind, Limits,
};

/// Why the text ends where it does. It decides what running out of text means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextEnd {
    /// The line or document ends here.
    Complete,
    /// The text continues, but the line length limit is reached.
    Limit,
    /// The next bytes are not UTF-8.
    InvalidUtf8,
    /// The name `axioms` of a pretty document's header follows.
    Axioms,
}

/// The kind of JSON value that starts at the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueKind {
    String,
    Object,
    Array,
    Forbidden(ForbiddenValue),
}

/// The name of an object member, with its offset.
pub(crate) struct Member<'a> {
    pub(crate) name: Cow<'a, str>,
    pub(crate) at: usize,
}

/// A position in JSON text. Everything is read in one forward pass.
pub(crate) struct Cursor<'a> {
    text: &'a str,
    position: usize,
    /// Where the last string started.
    string_start: usize,
    end: TextEnd,
    depth: usize,
    limits: &'a Limits,
}

impl<'a> Cursor<'a> {
    /// The longest UTF-8 prefix of `bytes`, which end because of `end`.
    pub(crate) fn new(bytes: &'a [u8], end: TextEnd, limits: &'a Limits) -> Self {
        let (text, end) = match std::str::from_utf8(bytes) {
            Ok(text) => (text, end),
            Err(error) => {
                let valid = std::str::from_utf8(&bytes[..error.valid_up_to()])
                    .expect("the prefix before the first UTF-8 error is valid");
                let cut = error.error_len().is_none() && end == TextEnd::Limit;
                (valid, if cut { end } else { TextEnd::InvalidUtf8 })
            }
        };
        Self {
            text,
            position: 0,
            string_start: 0,
            end,
            depth: 0,
            limits,
        }
    }

    pub(crate) fn position(&self) -> usize {
        self.position
    }

    /// The offset of the last string read.
    pub(crate) fn string_start(&self) -> usize {
        self.string_start
    }

    /// A fault at the cursor.
    pub(crate) fn fault(&self, kind: impl Into<ErrorKind>) -> Box<Fault> {
        Fault::new(self.position, kind)
    }

    /// The fault of needing more text than there is.
    fn end_fault(&self) -> Box<Fault> {
        let kind: ErrorKind = match self.end {
            TextEnd::Complete => JsonFault::UnexpectedEnd.into(),
            TextEnd::Axioms => JsonFault::UnexpectedCharacter.into(),
            TextEnd::InvalidUtf8 => EncodingFault::InvalidUtf8.into(),
            TextEnd::Limit => LimitKind::LineBytes {
                limit: self.limits.line_bytes.get(),
            }
            .into(),
        };
        Fault::new(self.text.len(), kind)
    }

    pub(crate) fn unexpected(&self) -> Box<Fault> {
        self.fault(JsonFault::UnexpectedCharacter)
    }

    /// Skip whitespace and return the next byte, or `None` at a regular end.
    pub(crate) fn peek_or_end(&mut self) -> Parsed<Option<u8>> {
        let bytes = self.text.as_bytes();
        loop {
            match bytes.get(self.position) {
                Some(b' ' | b'\t' | b'\n') => self.position += 1,
                Some(b'\r') => return Err(self.fault(EncodingFault::CarriageReturn)),
                Some(0xEF) if self.text[self.position..].starts_with('\u{FEFF}') => {
                    return Err(self.fault(EncodingFault::ByteOrderMark));
                }
                Some(&byte) => return Ok(Some(byte)),
                None if matches!(self.end, TextEnd::Complete | TextEnd::Axioms) => return Ok(None),
                None => return Err(self.end_fault()),
            }
        }
    }

    /// Skip whitespace and return the next byte, which must exist.
    pub(crate) fn peek(&mut self) -> Parsed<u8> {
        self.peek_or_end()?.ok_or_else(|| self.end_fault())
    }

    /// The kind of value that follows, without consuming it.
    pub(crate) fn value_kind(&mut self) -> Parsed<ValueKind> {
        let byte = self.peek()?;
        Ok(match byte {
            b'"' => ValueKind::String,
            b'{' => ValueKind::Object,
            b'[' => ValueKind::Array,
            b'-' => {
                let digit = self.text.as_bytes().get(self.position + 1);
                if digit.is_some_and(u8::is_ascii_digit) {
                    ValueKind::Forbidden(ForbiddenValue::Number)
                } else {
                    return Err(self.unexpected());
                }
            }
            b'0'..=b'9' => ValueKind::Forbidden(ForbiddenValue::Number),
            b'n' => self.keyword("null", ForbiddenValue::Null)?,
            b't' => self.keyword("true", ForbiddenValue::Boolean)?,
            b'f' => self.keyword("false", ForbiddenValue::Boolean)?,
            _ => return Err(self.unexpected()),
        })
    }

    fn keyword(&self, word: &str, value: ForbiddenValue) -> Parsed<ValueKind> {
        let rest = &self.text[self.position..];
        if rest.starts_with(word) {
            Ok(ValueKind::Forbidden(value))
        } else if word.starts_with(rest) {
            Err(self.end_fault())
        } else {
            Err(self.unexpected())
        }
    }

    /// Consume `byte`, which must be next.
    pub(crate) fn expect(&mut self, byte: u8) -> Parsed<()> {
        if self.peek()? == byte {
            self.position += 1;
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    /// Consume the string at the cursor. The next byte must be its quote.
    pub(crate) fn string(&mut self) -> Parsed<Cow<'a, str>> {
        if self.peek()? != b'"' {
            return Err(self.unexpected());
        }
        match StringToken::read(self.text, self.position) {
            Ok(token) => {
                self.string_start = self.position;
                self.position = token.end;
                Ok(token.value)
            }
            Err(StringFault::Unterminated) => Err(self.end_fault()),
            Err(StringFault::Invalid(fault)) => Err(fault),
        }
    }

    /// Enter the array or object whose bracket is at the cursor.
    pub(crate) fn enter(&mut self) -> Parsed<()> {
        if self.depth == self.limits.nesting_depth.get() {
            return Err(self.fault(LimitKind::NestingDepth {
                limit: self.limits.nesting_depth,
            }));
        }
        self.depth += 1;
        self.position += 1;
        Ok(())
    }

    /// Move to element `index` of the current array. `false` when the array
    /// ends instead; the cursor is then after its bracket.
    pub(crate) fn next_element(&mut self, index: usize) -> Parsed<bool> {
        match self.peek()? {
            b']' => {
                self.leave();
                return Ok(false);
            }
            b',' if index > 0 => self.position += 1,
            _ if index > 0 => return Err(self.unexpected()),
            _ => {}
        }
        let limit = self.limits.operands.get();
        if index >= limit {
            return Err(self.fault(LimitKind::Operands { limit }));
        }
        // Right after a comma an element must follow.
        if self.peek()? == b']' {
            return Err(self.unexpected());
        }
        Ok(true)
    }

    /// Move to the next member of the current object and read its name, but
    /// not the colon. `None` when the object ends instead.
    pub(crate) fn next_member(&mut self, first: bool) -> Parsed<Option<Member<'a>>> {
        match self.peek_member()? {
            None if first => return Ok(None),
            // No comma before `axioms`.
            None => return Err(self.end_fault()),
            Some(b'}') => {
                self.leave();
                return Ok(None);
            }
            Some(b',') if !first => {
                self.position += 1;
                if self.peek_member()?.is_none() {
                    return Ok(None);
                }
            }
            Some(_) if !first => return Err(self.unexpected()),
            Some(_) => {}
        }
        let at = self.position;
        let name = self.string()?;
        Ok(Some(Member { name, at }))
    }

    /// The next byte where a member may start. `None` only in front of the
    /// `axioms` member, at which a pretty header is cut off.
    fn peek_member(&mut self) -> Parsed<Option<u8>> {
        if self.depth == 1 && self.end == TextEnd::Axioms {
            self.peek_or_end()
        } else {
            self.peek().map(Some)
        }
    }

    fn leave(&mut self) {
        self.depth -= 1;
        self.position += 1;
    }

    /// Consume the colon after a member name.
    pub(crate) fn colon(&mut self) -> Parsed<()> {
        self.expect(b':')
    }

    /// Enter an array, or report the value that is there instead.
    pub(crate) fn enter_array(&mut self) -> Parsed<()> {
        match self.value_kind()? {
            ValueKind::Array => self.enter(),
            ValueKind::Forbidden(value) => Err(self.fault(value)),
            ValueKind::String | ValueKind::Object => Err(self.fault(ArgumentFault::ExpectedArray)),
        }
    }

    /// Skip one value, checking its syntax and that it holds only strings,
    /// arrays and objects.
    pub(crate) fn skip_value(&mut self) -> Parsed<()> {
        match self.value_kind()? {
            ValueKind::String => self.string().map(drop),
            ValueKind::Forbidden(value) => Err(self.fault(value)),
            ValueKind::Array => {
                self.enter()?;
                let mut index = 0;
                while self.next_element(index)? {
                    self.skip_value().at_index(index)?;
                    index += 1;
                }
                Ok(())
            }
            ValueKind::Object => {
                self.enter()?;
                let mut first = true;
                while let Some(member) = self.next_member(first)? {
                    self.colon()?;
                    self.skip_value().at_member(&member.name)?;
                    first = false;
                }
                Ok(())
            }
        }
    }

    /// Go back to `position` in the current array or object.
    pub(crate) fn revisit(&mut self, position: usize) {
        self.position = position;
    }
}
