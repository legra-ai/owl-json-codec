//! Codes such as `\u200B` for the characters that a caller chooses.

use std::{fmt::Write, ops::RangeInclusive};

/// Writes a code for each character that a function chooses.
#[derive(Clone, Copy)]
pub(crate) struct Codes(fn(char) -> bool);

impl Codes {
    /// The characters that never get a code and are never asked about.
    const PRINTABLE_ASCII: RangeInclusive<u8> = b' '..=b'~';

    pub(crate) const fn new(chosen: fn(char) -> bool) -> Self {
        Self(chosen)
    }

    /// Put the codes in `text` from byte `start`. That part is compact JSON,
    /// in which only strings have other characters than printable ASCII, and
    /// each of them stands for itself.
    pub(crate) fn put(self, text: &mut String, start: usize) {
        let Some(first) = self.first(&text[start..]) else {
            return;
        };
        let after = text.split_off(start + first);
        let mut rest = after.as_str();
        while let Some(at) = self.first(rest) {
            let (before, from) = rest.split_at(at);
            text.push_str(before);
            let mut characters = from.chars();
            if let Some(character) = characters.next() {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    write!(text, "\\u{unit:04X}").expect("a String accepts all text");
                }
            }
            rest = characters.as_str();
        }
        text.push_str(rest);
    }

    /// Where the first chosen character is.
    fn first(self, text: &str) -> Option<usize> {
        let bytes = text.as_bytes();
        let mut from = 0;
        loop {
            // The first byte of a character is never a printable one, unless
            // the character is.
            let is_other = |byte: &u8| !Self::PRINTABLE_ASCII.contains(byte);
            from += bytes[from..].iter().position(is_other)?;
            let character = text[from..].chars().next()?;
            if (self.0)(character) {
                return Some(from);
            }
            from += character.len_utf8();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Codes;

    #[test]
    fn only_the_chosen_characters_get_a_code() {
        let codes = |chosen, start: usize| {
            let mut text = "é\\\\\u{200B}\u{7f}😀 ~\"é".to_owned();
            Codes::new(chosen).put(&mut text, start);
            text
        };
        assert_eq!(
            codes(|_| true, 0),
            r#"\u00E9\\\u200B\u007F\uD83D\uDE00 ~"\u00E9"#
        );
        assert_eq!(codes(|it| it == '\u{200B}', 0), "é\\\\\\u200B\u{7f}😀 ~\"é");
        assert_eq!(codes(|it| it == 'é', 2), "é\\\\\u{200B}\u{7f}😀 ~\"\\u00E9");
        assert_eq!(codes(|_| false, 0), "é\\\\\u{200B}\u{7f}😀 ~\"é");
    }

    #[test]
    fn printable_ascii_is_not_asked_about() {
        let printable: String = (' '..='~').collect();
        let mut text = printable.clone();
        let refuse = |character: char| -> bool { panic!("asked about {character:?}") };
        Codes::new(refuse).put(&mut text, 0);
        assert_eq!(text, printable);
    }
}
