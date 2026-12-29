//! Indented text for the pretty form.

/// One level of indentation.
const INDENT: &str = "  ";

/// Lays out one compact JSON value: on one line when it fits, otherwise with
/// one element or member per line.
///
/// Widths and columns count characters, not bytes.
pub(crate) struct Layout<'a> {
    text: &'a str,
    /// Whether every character of `text` is one byte.
    is_ascii: bool,
    /// The line width the layout aims at.
    width: usize,
    at: usize,
    out: &'a mut String,
}

impl<'a> Layout<'a> {
    /// Append `text`, which is valid compact JSON, at `level` levels of
    /// indentation and after `used` characters on the current line.
    pub(crate) fn append(
        out: &'a mut String,
        text: &'a str,
        width: usize,
        level: usize,
        used: usize,
    ) {
        let mut layout = Layout {
            text,
            is_ascii: text.is_ascii(),
            width,
            at: 0,
            out,
        };
        layout.value(level, used);
    }

    /// Append the members of the object `text`, each on its own line at
    /// `level`, without the braces around them.
    pub(crate) fn append_members(out: &'a mut String, text: &'a str, width: usize, level: usize) {
        let mut layout = Layout {
            text,
            is_ascii: text.is_ascii(),
            width,
            at: 1,
            out,
        };
        layout.members(level);
    }

    fn byte(&self) -> u8 {
        self.text.as_bytes()[self.at]
    }

    fn line(&mut self, level: usize) {
        self.out.push('\n');
        for _ in 0..level {
            self.out.push_str(INDENT);
        }
    }

    /// Lay out the value at the cursor.
    fn value(&mut self, level: usize, used: usize) {
        let open = self.byte();
        if open == b'"' {
            let end = self.string_end(self.at);
            return self.copy(end);
        }
        if let Some(end) = self.fits(self.width.saturating_sub(used)) {
            return self.inline(end);
        }
        if matches!(self.text.as_bytes()[self.at + 1], b']' | b'}') {
            // Nothing in it can have a line of its own.
            return self.copy(self.at + 2);
        }
        self.copy(self.at + 1);
        if open == b'[' {
            self.elements(level);
        } else if self.has_one_member() {
            // The only member stays next to its brace.
            self.member(level, used + 1);
        } else {
            self.line(level + 1);
            self.members(level + 1);
            self.line(level);
        }
        self.copy(self.at + 1);
    }

    fn elements(&mut self, level: usize) {
        loop {
            self.line(level + 1);
            self.value(level + 1, (level + 1) * INDENT.len());
            if self.byte() != b',' {
                break;
            }
            self.copy(self.at + 1);
        }
        self.line(level);
    }

    /// Lay out members up to the closing brace.
    fn members(&mut self, level: usize) {
        loop {
            self.member(level, level * INDENT.len());
            if self.byte() != b',' {
                break;
            }
            self.copy(self.at + 1);
            self.line(level);
        }
    }

    fn member(&mut self, level: usize, used: usize) {
        let name_end = self.string_end(self.at);
        let used = used + self.characters(self.at, name_end) + 2;
        self.copy(name_end + 1);
        self.out.push(' ');
        self.value(level, used);
    }

    fn copy(&mut self, end: usize) {
        self.out.push_str(&self.text[self.at..end]);
        self.at = end;
    }

    /// The number of characters from byte `start` to `end`.
    fn characters(&self, start: usize, end: usize) -> usize {
        if self.is_ascii {
            end - start
        } else {
            self.text[start..end].chars().count()
        }
    }

    /// The offset after the string at `start`.
    fn string_end(&self, start: usize) -> usize {
        let bytes = self.text.as_bytes();
        let mut at = start + 1;
        while bytes[at] != b'"' {
            at += if bytes[at] == b'\\' { 2 } else { 1 };
        }
        at + 1
    }

    /// The end of the array or object at the cursor, when it fits on one line
    /// of `width`, spaces included.
    fn fits(&self, width: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        let (mut at, mut depth, mut length) = (self.at, 0_usize, 0_usize);
        while length < width {
            match bytes[at] {
                b'"' => {
                    let end = self.string_end(at);
                    length += self.characters(at, end);
                    at = end;
                    continue;
                }
                b'[' | b'{' => depth += 1,
                b']' | b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(at + 1);
                    }
                }
                // A comma or a colon, and the space after it.
                _ => length += 1,
            }
            length += 1;
            at += 1;
        }
        None
    }

    /// Copy up to `end` with a space after each comma and colon.
    fn inline(&mut self, end: usize) {
        while self.at < end {
            match self.byte() {
                b'"' => self.copy(self.string_end(self.at)),
                b',' | b':' => {
                    self.copy(self.at + 1);
                    self.out.push(' ');
                }
                _ => self.copy(self.at + 1),
            }
        }
    }

    /// Whether the object whose first member is at the cursor has no other.
    fn has_one_member(&self) -> bool {
        let bytes = self.text.as_bytes();
        let (mut at, mut depth) = (self.at, 0_usize);
        loop {
            match bytes[at] {
                b'"' => {
                    at = self.string_end(at);
                    continue;
                }
                b',' if depth == 0 => return false,
                b'}' if depth == 0 => return true,
                b'[' | b'{' => depth += 1,
                b']' | b'}' => depth -= 1,
                _ => {}
            }
            at += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Layout;

    #[test]
    fn long_values_break_and_short_ones_do_not() {
        let mut out = String::new();
        Layout::append(&mut out, r#"{"Class":"a,\":b"}"#, 88, 2, 4);
        assert_eq!(out, r#"{"Class": "a,\":b"}"#);

        let long = "x".repeat(60);
        let text = format!(r#"{{"K":["{long}",{{"L":["a","b"]}},"{long}"],"m":"n"}}"#);
        let mut out = String::new();
        Layout::append(&mut out, &text, 88, 0, 0);
        let expected = format!(
            "{{\n  \"K\": [\n    \"{long}\",\n    {{\"L\": [\"a\", \"b\"]}},\n    \"{long}\"\n  ],\n  \"m\": \"n\"\n}}"
        );
        assert_eq!(out, expected);

        let text = format!(r#"{{"K":["{long}","{long}"]}}"#);
        let mut out = String::new();
        Layout::append(&mut out, &text, 88, 1, 2);
        let expected = format!("{{\"K\": [\n    \"{long}\",\n    \"{long}\"\n  ]}}");
        assert_eq!(out, expected);
    }
}
