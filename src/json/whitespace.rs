//! What may stand between two tokens.

/// Whether `byte` is JSON whitespace (RFC 8259 §2). A carriage return is, so
/// a line can end as on Windows. Only a line feed ends one.
pub(crate) const fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}
