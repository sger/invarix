//! Conversion between UTF-8 byte offsets and line/column positions.
//!
//! Conventions:
//!
//! - Offsets are UTF-8 byte offsets into the source text and must lie on a `char`
//!   boundary. `text.len()` (end of input) is a valid offset.
//! - Lines and columns are **1-based**. `column` counts UTF-8 bytes from the line start
//!   (as swiftc and clang do); `utf16_column` counts UTF-16 code units (LSP's `character`
//!   is `utf16_column - 1`).
//! - Only `\n` ends a line, so `\r\n` is one line break and a lone `\r` is an ordinary
//!   character. The `\r` of a CRLF pair and the `\n` itself belong to the line they end.

use serde::Serialize;
use thiserror::Error;

/// A resolved location in a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Position {
    /// UTF-8 byte offset from the start of the source.
    pub offset: usize,
    /// 1-based line number.
    pub line: usize,
    /// 1-based column in UTF-8 bytes.
    pub column: usize,
    /// 1-based column in UTF-16 code units.
    pub utf16_column: usize,
}

/// A half-open range `[start, end)` between two resolved positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Span {
    /// First byte of the range.
    pub start: Position,
    /// One past the last byte of the range.
    pub end: Position,
}

/// Why an offset or position could not be converted.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OffsetError {
    /// The offset is past the end of the text.
    #[error("offset {offset} is past the end of the text ({len} bytes)")]
    OutOfBounds {
        /// Requested offset.
        offset: usize,
        /// Length of the text in bytes.
        len: usize,
    },
    /// The offset falls inside a multi-byte character.
    #[error("offset {offset} is not on a character boundary")]
    NotCharBoundary {
        /// Requested offset.
        offset: usize,
    },
    /// The line does not exist.
    #[error("line {line} is out of range (1..={lines})")]
    LineOutOfRange {
        /// Requested line (1-based).
        line: usize,
        /// Number of lines in the text.
        lines: usize,
    },
    /// The column does not exist on that line, or falls inside a character.
    #[error("column {column} is not a valid position on line {line}")]
    InvalidColumn {
        /// Requested line (1-based).
        line: usize,
        /// Requested column (1-based).
        column: usize,
    },
    /// The range ends before it starts.
    #[error("range end {end} is before its start {start}")]
    InvertedRange {
        /// Start offset.
        start: usize,
        /// End offset.
        end: usize,
    },
}

/// Line table for one text. Construction is `O(n)`; lookups are `O(log lines)`.
#[derive(Debug, Clone)]
pub struct LineIndex<'a> {
    text: &'a str,
    /// Byte offset of the first byte of each line. Invariant: non-empty, starts with 0,
    /// strictly increasing, every entry `<= text.len()`.
    line_starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    /// Builds the line table for `text`.
    pub fn new(text: &'a str) -> Self {
        let mut line_starts = vec![0];
        line_starts.extend(
            text.bytes()
                .enumerate()
                .filter(|&(_, byte)| byte == b'\n')
                .map(|(i, _)| i + 1),
        );
        Self { text, line_starts }
    }

    /// The indexed text.
    pub fn text(&self) -> &'a str {
        self.text
    }

    /// Number of lines: the number of `\n` plus one.
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// Resolves a byte offset to a [`Position`].
    pub fn position(&self, offset: usize) -> Result<Position, OffsetError> {
        self.check_offset(offset)?;
        // `line_starts[0] == 0 <= offset`, so the partition point is at least 1.
        let line_idx = self
            .line_starts
            .partition_point(|&start| start <= offset)
            .saturating_sub(1);
        let start = self.line_starts.get(line_idx).copied().unwrap_or(0);
        let prefix = self.text.get(start..offset).unwrap_or("");
        Ok(Position {
            offset,
            line: line_idx + 1,
            column: offset - start + 1,
            utf16_column: prefix.encode_utf16().count() + 1,
        })
    }

    /// Resolves a byte range to a [`Span`].
    pub fn span(&self, start: usize, end: usize) -> Result<Span, OffsetError> {
        if end < start {
            return Err(OffsetError::InvertedRange { start, end });
        }
        Ok(Span {
            start: self.position(start)?,
            end: self.position(end)?,
        })
    }

    /// Byte offset of a 1-based `line` and 1-based UTF-8 byte `column`.
    pub fn offset(&self, line: usize, column: usize) -> Result<usize, OffsetError> {
        let (start, limit) = self.line_bounds(line)?;
        let invalid = OffsetError::InvalidColumn { line, column };
        let offset = column
            .checked_sub(1)
            .and_then(|c| start.checked_add(c))
            .ok_or(invalid.clone())?;
        if offset > limit || !self.text.is_char_boundary(offset) {
            return Err(invalid);
        }
        Ok(offset)
    }

    /// Byte offset of a 1-based `line` and 1-based UTF-16 `utf16_column`.
    pub fn offset_utf16(&self, line: usize, utf16_column: usize) -> Result<usize, OffsetError> {
        let (start, limit) = self.line_bounds(line)?;
        let invalid = OffsetError::InvalidColumn {
            line,
            column: utf16_column,
        };
        let target = utf16_column.checked_sub(1).ok_or(invalid.clone())?;
        let mut units = 0;
        let mut offset = start;
        let line_text = self.text.get(start..limit).unwrap_or("");
        for ch in line_text.chars() {
            if units >= target {
                break;
            }
            units += ch.len_utf16();
            offset += ch.len_utf8();
        }
        // `units > target` means the column points into a surrogate pair.
        if units == target {
            Ok(offset)
        } else {
            Err(invalid)
        }
    }

    fn check_offset(&self, offset: usize) -> Result<(), OffsetError> {
        if offset > self.text.len() {
            return Err(OffsetError::OutOfBounds {
                offset,
                len: self.text.len(),
            });
        }
        if !self.text.is_char_boundary(offset) {
            return Err(OffsetError::NotCharBoundary { offset });
        }
        Ok(())
    }

    /// `(start, limit)` for a 1-based line: the first byte and the last valid offset on
    /// it (the position of its `\n`, or the end of the text for the last line).
    fn line_bounds(&self, line: usize) -> Result<(usize, usize), OffsetError> {
        let out_of_range = OffsetError::LineOutOfRange {
            line,
            lines: self.line_count(),
        };
        let idx = line.checked_sub(1).ok_or(out_of_range.clone())?;
        let start = *self.line_starts.get(idx).ok_or(out_of_range)?;
        let limit = match self.line_starts.get(idx + 1) {
            Some(next) => next - 1,
            None => self.text.len(),
        };
        Ok((start, limit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(index: &LineIndex<'_>, offset: usize) -> (usize, usize, usize) {
        match index.position(offset) {
            Ok(p) => (p.line, p.column, p.utf16_column),
            Err(e) => panic!("position({offset}) failed: {e}"),
        }
    }

    #[test]
    fn empty_text_has_one_line() {
        let index = LineIndex::new("");
        assert_eq!(index.line_count(), 1);
        assert_eq!(pos(&index, 0), (1, 1, 1));
    }

    #[test]
    fn lf_lines() {
        let index = LineIndex::new("ab\ncd\n");
        assert_eq!(index.line_count(), 3);
        assert_eq!(pos(&index, 0), (1, 1, 1));
        assert_eq!(pos(&index, 2), (1, 3, 3)); // the '\n'
        assert_eq!(pos(&index, 3), (2, 1, 1));
        assert_eq!(pos(&index, 6), (3, 1, 1)); // end of input after trailing newline
    }

    #[test]
    fn crlf_is_one_line_break() {
        let index = LineIndex::new("ab\r\ncd");
        assert_eq!(index.line_count(), 2);
        assert_eq!(pos(&index, 4), (2, 1, 1));
        assert_eq!(pos(&index, 5), (2, 2, 2));
    }

    #[test]
    fn lone_cr_is_not_a_line_break() {
        let index = LineIndex::new("a\rb");
        assert_eq!(index.line_count(), 1);
        assert_eq!(pos(&index, 2), (1, 3, 3));
    }

    #[test]
    fn multibyte_and_astral_columns() {
        // 'é' = 2 bytes / 1 UTF-16 unit, '挨' = 3 / 1, '🐶' = 4 / 2.
        let text = "é挨🐶x";
        let index = LineIndex::new(text);
        assert_eq!(pos(&index, 0), (1, 1, 1));
        assert_eq!(pos(&index, 2), (1, 3, 2));
        assert_eq!(pos(&index, 5), (1, 6, 3));
        assert_eq!(pos(&index, 9), (1, 10, 5));
        assert_eq!(index.offset_utf16(1, 5), Ok(9));
        assert_eq!(index.offset(1, 10), Ok(9));
    }

    #[test]
    fn errors_instead_of_panics() {
        let index = LineIndex::new("é\n🐶");
        assert_eq!(
            index.position(99),
            Err(OffsetError::OutOfBounds { offset: 99, len: 7 })
        );
        assert_eq!(
            index.position(1),
            Err(OffsetError::NotCharBoundary { offset: 1 })
        );
        assert_eq!(
            index.offset(3, 1),
            Err(OffsetError::LineOutOfRange { line: 3, lines: 2 })
        );
        assert_eq!(
            index.offset(0, 1),
            Err(OffsetError::LineOutOfRange { line: 0, lines: 2 })
        );
        assert!(index.offset(1, 0).is_err());
        assert!(index.offset(1, 2).is_err()); // inside 'é'
        assert!(index.offset(1, 9).is_err()); // past the line end
        assert!(index.offset_utf16(2, 2).is_err()); // inside the surrogate pair of '🐶'
        assert_eq!(index.offset_utf16(2, 3), Ok(7));
        assert_eq!(
            index.span(3, 1),
            Err(OffsetError::InvertedRange { start: 3, end: 1 })
        );
    }

    #[test]
    fn span_resolves_both_ends() -> Result<(), OffsetError> {
        let index = LineIndex::new("let a\r\nlet b");
        let span = index.span(7, 12)?;
        assert_eq!((span.start.line, span.start.column), (2, 1));
        assert_eq!((span.end.line, span.end.column), (2, 6));
        Ok(())
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    fn text() -> impl Strategy<Value = String> {
        let piece = prop::sample::select(vec!["a", "Z", " ", "é", "挨", "🐶", "\n", "\r\n", "\r"]);
        prop::collection::vec(piece, 0..64).prop_map(|pieces| pieces.concat())
    }

    proptest! {
        #[test]
        fn offsets_round_trip(text in text()) {
            let index = LineIndex::new(&text);
            prop_assert_eq!(index.line_count(), text.matches('\n').count() + 1);

            let mut previous: Option<Position> = None;
            for offset in (0..=text.len()).filter(|&o| text.is_char_boundary(o)) {
                let p = index.position(offset).map_err(|e| TestCaseError::fail(e.to_string()))?;
                prop_assert_eq!(p.offset, offset);
                prop_assert_eq!(index.offset(p.line, p.column), Ok(offset));
                prop_assert_eq!(index.offset_utf16(p.line, p.utf16_column), Ok(offset));
                if let Some(prev) = previous {
                    prop_assert!((prev.line, prev.column) < (p.line, p.column));
                    prop_assert!((prev.line, prev.utf16_column) < (p.line, p.utf16_column));
                }
                previous = Some(p);
            }
        }

        #[test]
        fn arbitrary_offsets_never_panic(text in text(), offset in 0usize..300, line in 0usize..80, column in 0usize..80) {
            let index = LineIndex::new(&text);
            let _ = index.position(offset);
            let _ = index.offset(line, column);
            let _ = index.offset_utf16(line, column);
        }
    }
}
