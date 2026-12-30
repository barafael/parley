// Copyright 2026 the Parley Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::ops::Range;

use parley::{
    Affinity, BaseDirection, Cursor, InlinePadding, Layout, PositionedLayoutItem, Selection,
    StyleProperty, WhiteSpaceCollapse,
};

use crate::test_name;
use crate::util::{ColorBrush, TestEnv};

const PADDING: InlinePadding = InlinePadding {
    start: 10.,
    end: 4.,
};

/// The x of each glyph, per line, in visual order.
fn glyph_xs(layout: &Layout<ColorBrush>) -> Vec<Vec<f32>> {
    layout
        .lines()
        .map(|line| {
            line.items()
                .filter_map(|item| match item {
                    PositionedLayoutItem::GlyphRun(run) => Some(run),
                    _ => None,
                })
                .flat_map(|run| run.positioned_glyphs().map(|glyph| glyph.x))
                .collect()
        })
        .collect()
}

/// `text` laid out at `max_advance`, with `padding` at each of `ranges`.
fn layout_with(
    env: &mut TestEnv,
    text: &str,
    ranges: impl IntoIterator<Item = Range<usize>>,
    padding: InlinePadding,
    direction: BaseDirection,
    max_advance: Option<f32>,
) -> Layout<ColorBrush> {
    let mut builder = env.ranged_builder(text);
    builder.set_base_direction(direction);
    for range in ranges {
        builder.push_inline_padding(range, padding);
    }
    let mut layout = builder.build(text);
    layout.break_all_lines(max_advance);
    layout
}

#[test]
fn inline_padding_adds_room_around_the_span() {
    let mut env = TestEnv::new(test_name!(), None);
    let ltr = BaseDirection::Ltr;
    let plain = layout_with(&mut env, "abc", None, PADDING, ltr, None);
    let padded = layout_with(&mut env, "abc", Some(1..2), PADDING, ltr, None);
    assert_eq!(padded.width(), plain.width() + 14.);
    let (plain, padded) = (&glyph_xs(&plain)[0], &glyph_xs(&padded)[0]);
    assert_eq!(padded[0], plain[0]);
    assert_eq!(padded[1], plain[1] + 10.);
    assert_eq!(padded[2], plain[2] + 14.);
}

/// The room is outside the span's first and last character in logical order, so in right-to-left
/// text the start is on the right.
#[test]
fn inline_padding_follows_the_direction() {
    let mut env = TestEnv::new(test_name!(), None);
    let rtl = BaseDirection::Rtl;
    let text = "سلم";
    let plain = layout_with(&mut env, text, None, PADDING, rtl, None);
    let padded = layout_with(&mut env, text, Some(0..text.len()), PADDING, rtl, None);
    assert_eq!(padded.width(), plain.width() + 14.);
    let (plain, padded) = (&glyph_xs(&plain)[0], &glyph_xs(&padded)[0]);
    // The visually first glyph is the logically last one, so the end's room is on its left.
    assert_eq!(padded[0], plain[0] + 4.);
}

/// Unlike an inline box, the room adds no character, so it can't add a break opportunity.
#[test]
fn inline_padding_adds_no_break_opportunity() {
    let mut env = TestEnv::new(test_name!(), None);
    let layout = layout_with(
        &mut env,
        "abc",
        Some(1..2),
        PADDING,
        BaseDirection::Ltr,
        Some(0.),
    );
    assert_eq!(layout.len(), 1);
}

/// Where a line breaks inside the span, the lines get no room at the break.
#[test]
fn inline_padding_is_sliced_at_line_breaks() {
    let mut env = TestEnv::new(test_name!(), None);
    let ltr = BaseDirection::Ltr;
    let text = "aa bb";
    let plain = layout_with(&mut env, text, None, PADDING, ltr, Some(0.));
    let padded = layout_with(&mut env, text, Some(0..text.len()), PADDING, ltr, Some(0.));
    assert_eq!(padded.len(), 2);
    let lines = |layout: &Layout<ColorBrush>| {
        layout
            .lines()
            .map(|line| line.metrics().advance)
            .collect::<Vec<_>>()
    };
    let (plain_lines, padded_lines) = (lines(&plain), lines(&padded));
    assert_eq!(padded_lines[0], plain_lines[0] + 10.);
    assert_eq!(padded_lines[1], plain_lines[1] + 4.);
    let (plain, padded) = (glyph_xs(&plain), glyph_xs(&padded));
    assert_eq!(padded[0][0], plain[0][0] + 10.);
    assert_eq!(padded[1], plain[1]);
}

/// A span that starts a line keeps its room, though line breaking reshapes the line's start.
#[test]
fn inline_padding_at_the_start_of_a_line() {
    let mut env = TestEnv::new(test_name!(), None);
    let ltr = BaseDirection::Ltr;
    let text = "aa bb";
    let plain = layout_with(&mut env, text, None, PADDING, ltr, Some(0.));
    let padded = layout_with(&mut env, text, Some(3..text.len()), PADDING, ltr, Some(0.));
    let (plain, padded) = (glyph_xs(&plain), glyph_xs(&padded));
    assert_eq!(padded[0], plain[0]);
    assert_eq!(padded[1][0], plain[1][0] + 10.);
}

/// The room of nested spans that start or end at the same character adds up.
#[test]
fn inline_padding_of_nested_spans_adds_up() {
    let mut env = TestEnv::new(test_name!(), None);
    let ltr = BaseDirection::Ltr;
    let plain = layout_with(&mut env, "abc", None, PADDING, ltr, None);
    let padded = layout_with(&mut env, "abc", [0..2, 1..2], PADDING, ltr, None);
    let (plain, padded) = (&glyph_xs(&plain)[0], &glyph_xs(&padded)[0]);
    assert_eq!(padded[0], plain[0] + 10.);
    assert_eq!(padded[1], plain[1] + 20.);
    assert_eq!(padded[2], plain[2] + 28.);
}

#[test]
fn inline_padding_counts_toward_content_widths() {
    let mut env = TestEnv::new(test_name!(), None);
    let ltr = BaseDirection::Ltr;
    let plain = layout_with(&mut env, "ab cd", None, PADDING, ltr, None);
    let padded = layout_with(&mut env, "ab cd", Some(0..2), PADDING, ltr, None);
    let (plain, padded) = (
        plain.calculate_content_widths(),
        padded.calculate_content_widths(),
    );
    assert_eq!(padded.min, plain.min + 14.);
    assert_eq!(padded.max, plain.max + 14.);
}

/// A tree builder span's room surrounds its text and its children's. Collapsed whitespace is in
/// the span it starts in.
#[test]
fn inline_padding_of_a_tree_span() {
    let mut env = TestEnv::new(test_name!(), None);
    let mut builder = env.tree_builder();
    builder.push_style_modification_span(&[StyleProperty::WhiteSpaceCollapse(
        WhiteSpaceCollapse::Collapse,
    )]);
    builder.push_text("a ");
    builder.push_style_modification_span(None);
    builder.set_inline_padding(PADDING);
    builder.push_text(" b");
    builder.push_style_modification_span(None);
    builder.push_text("c ");
    builder.pop_style_span();
    builder.pop_style_span();
    builder.push_text(" d");
    let (mut layout, text) = builder.build();
    layout.break_all_lines(None);
    assert_eq!(text, "a bc d");
    let tree = glyph_xs(&layout);
    // The ranged builder with the range the span should have.
    let ranged = layout_with(
        &mut env,
        &text,
        Some(2..5),
        PADDING,
        BaseDirection::Ltr,
        None,
    );
    assert_eq!(tree, glyph_xs(&ranged));
}

#[test]
fn inline_padding_selection() {
    let mut env = TestEnv::new(test_name!(), None);
    let text = "Some `code` here";
    let code = 5..11;
    let layout = layout_with(
        &mut env,
        text,
        Some(code.clone()),
        InlinePadding::uniform(6.),
        BaseDirection::Ltr,
        None,
    );
    let selection = Selection::new(
        Cursor::from_byte_index(&layout, code.start, Affinity::Downstream),
        Cursor::from_byte_index(&layout, code.end, Affinity::Downstream),
    );
    env.render_and_check_snapshot(&layout, None, &selection.geometry(&layout));
}
