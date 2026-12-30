// Copyright 2026 the Parley Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use alloc::vec::Vec;
use core::ops::Range;

/// Room at the inline start and end of a span of text.
///
/// This is the room that [padding], borders and margins of a non-atomic inline box take up in
/// CSS, like the padding of a `<code>` element. Unlike an [`InlineBox`](crate::InlineBox), it adds
/// no character to the text and so doesn't change where lines can break.
///
/// The room is added outside the span's first and last character, and is part of their
/// clusters' advances. Where a line breaks inside the span, the lines get no room at the break
/// (this is CSS's `box-decoration-break: slice`). The start is on the left in left-to-right text
/// and on the right in right-to-left text, following the bidi level of the span's first and
/// last character.
///
/// [padding]: https://www.w3.org/TR/css-box-4/#padding-physical
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InlinePadding {
    /// The room before the span's first character, in logical order.
    pub start: f32,
    /// The room after the span's last character, in logical order.
    pub end: f32,
}

impl InlinePadding {
    /// No room on either side.
    pub const ZERO: Self = Self { start: 0., end: 0. };

    /// The same room on both sides.
    pub const fn uniform(padding: f32) -> Self {
        Self {
            start: padding,
            end: padding,
        }
    }

    pub(crate) fn is_zero(self) -> bool {
        self.start == 0. && self.end == 0.
    }
}

/// An [`InlinePadding`] of the text at the byte offsets `range`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PaddedRange {
    pub(crate) range: Range<usize>,
    pub(crate) padding: InlinePadding,
}

/// The room at a byte offset of the text: of the spans that start there, and of those that end
/// there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PaddingEdge {
    pub(crate) index: usize,
    pub(crate) start: f32,
    pub(crate) end: f32,
}

/// Collects the edges of `ranges` into `edges`, sorted by index, with one entry per index.
///
/// Empty ranges and ranges without room are skipped.
pub(crate) fn collect_padding_edges(ranges: &[PaddedRange], edges: &mut Vec<PaddingEdge>) {
    edges.clear();
    for PaddedRange { range, padding } in ranges {
        if range.is_empty() || padding.is_zero() {
            continue;
        }
        edges.push(PaddingEdge {
            index: range.start,
            start: padding.start,
            end: 0.,
        });
        edges.push(PaddingEdge {
            index: range.end,
            start: 0.,
            end: padding.end,
        });
    }
    edges.sort_unstable_by_key(|edge| edge.index);
    edges.dedup_by(|edge, kept| {
        let same = edge.index == kept.index;
        if same {
            kept.start += edge.start;
            kept.end += edge.end;
        }
        same
    });
}

/// The room of the spans starting at byte `start`, and of those ending at byte `end`.
pub(crate) fn padding_between(edges: &[PaddingEdge], start: usize, end: usize) -> (f32, f32) {
    let at = |index| {
        edges
            .binary_search_by_key(&index, |edge| edge.index)
            .ok()
            .map(|i| edges[i])
    };
    (
        at(start).map_or(0., |edge| edge.start),
        at(end).map_or(0., |edge| edge.end),
    )
}
