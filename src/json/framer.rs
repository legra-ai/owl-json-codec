//! Finding the end of a JSON object without holding or parsing it.

use super::string;

/// What the framer found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Framing {
    /// The object is complete and ends before this offset.
    Complete { end: usize },
    /// The top-level object has an `axioms` member. Its name starts at `name`
    /// and the colon after it is at `colon`.
    Axioms { name: usize, colon: usize },
    /// More bytes are needed.
    Incomplete,
}

/// Counts brackets outside strings, from the opening brace of an object.
///
/// It keeps its place between calls, so every byte is looked at once however
/// the bytes arrive. It does not check the syntax. Invalid text may end
/// early or late, and the parser then reports the error.
#[derive(Debug, Default)]
pub(crate) struct Framer {
    position: usize,
    depth: usize,
    in_string: bool,
    string_start: usize,
    string_end: usize,
}

impl Framer {
    /// The longest way to write the name `axioms`: each letter as `\u` and
    /// four digits, in quotes.
    const LONGEST_AXIOMS: usize = 6 * "axioms".len() + 2;

    /// A framer that starts at `position`, at the object's opening brace.
    pub(crate) fn at(position: usize) -> Self {
        Self {
            position,
            ..Self::default()
        }
    }

    /// Continue over `bytes`, which start where they started before and may
    /// have grown. `header` also looks for the `axioms` member.
    pub(crate) fn advance(&mut self, bytes: &[u8], header: bool) -> Framing {
        while self.position < bytes.len() {
            if self.in_string {
                if !self.skip_string(bytes) {
                    return Framing::Incomplete;
                }
                continue;
            }
            match bytes[self.position] {
                b'"' => {
                    self.in_string = true;
                    self.string_start = self.position;
                }
                b'{' | b'[' => self.depth += 1,
                b'}' | b']' => {
                    self.depth = self.depth.saturating_sub(1);
                    if self.depth == 0 {
                        return Framing::Complete {
                            end: self.position + 1,
                        };
                    }
                }
                b':' if header && self.depth == 1 && self.names_axioms(bytes) => {
                    return Framing::Axioms {
                        name: self.string_start,
                        colon: self.position,
                    };
                }
                _ => {}
            }
            self.position += 1;
        }
        Framing::Incomplete
    }

    /// Move past the end of the current string. `false` when it is not there.
    fn skip_string(&mut self, bytes: &[u8]) -> bool {
        while let Some(found) = memchr::memchr2(b'"', b'\\', &bytes[self.position..]) {
            let at = self.position + found;
            if bytes[at] == b'"' {
                self.in_string = false;
                self.string_end = at + 1;
                self.position = at + 1;
                return true;
            }
            if at + 1 == bytes.len() {
                // The escaped character has not arrived yet.
                self.position = at;
                return false;
            }
            self.position = at + 2;
        }
        self.position = bytes.len();
        false
    }

    /// Whether the last string, which the colon follows, says `axioms`.
    ///
    /// Invalid text can have many colons after one long string, so only a
    /// string that is short enough is decoded.
    fn names_axioms(&self, bytes: &[u8]) -> bool {
        if self.string_end.saturating_sub(self.string_start) > Self::LONGEST_AXIOMS {
            return false;
        }
        bytes
            .get(self.string_start..self.string_end)
            .and_then(|token| std::str::from_utf8(token).ok())
            .and_then(|token| string::whole(token).ok().flatten())
            .is_some_and(|name| name == "axioms")
    }
}
