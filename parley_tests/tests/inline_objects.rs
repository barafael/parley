// Copyright 2026 the Parley Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use parley::{Affinity, BaseDirection, Cursor, InlineBox, Layout, Selection, VerticalAlign};

use crate::test_name;
use crate::util::{ColorBrush, TestEnv};

fn inline_box(index: usize) -> InlineBox {
    InlineBox {
        id: 0,
        index,
        width: 20.,
        height: 10.,
        baseline: None,
        vertical_align: VerticalAlign::BASELINE,
        break_before: Some(true),
        break_after: Some(true),
    }
}

#[test]
fn inline_object_can_be_resized_after_building() {
    let mut env = TestEnv::new(test_name!(), None);
    let text = "ab\u{FFFC}cd";
    let mut layout = |width| {
        let mut builder = env.ranged_builder(text);
        builder.push_inline_box(InlineBox {
            width,
            ..inline_box(2)
        });
        builder.build(text)
    };
    let widths = |mut layout: Layout<ColorBrush>| {
        layout.break_all_lines(None);
        (layout.calculate_content_widths().max, layout.width())
    };
    assert_ne!(widths(layout(20.)), widths(layout(50.)));
    // Editing a box gives the same widths as building with the edited box.
    let (mut edited, built) = (layout(20.), layout(50.));
    edited.edit_inline_box(0, |inline_box| inline_box.width = 50.);
    assert_eq!(widths(edited), widths(built));
}

#[test]
fn inline_object_in_bidi_text() {
    let mut env = TestEnv::new(test_name!(), None);
    for (case, direction, before, after) in [
        ("ltr", BaseDirection::Ltr, "ab سلم", " cd"),
        ("rtl", BaseDirection::Rtl, "سلم 12", " 34"),
    ] {
        let mut builder = env.tree_builder();
        builder.set_base_direction(direction);
        builder.push_text(before);
        builder.push_inline_box(inline_box(0));
        builder.push_text(after);
        let (mut layout, text) = builder.build();
        layout.break_all_lines(None);
        // Select the box and the text after it.
        let selection = Selection::new(
            Cursor::from_byte_index(&layout, before.len(), Affinity::Downstream),
            Cursor::from_byte_index(&layout, text.len(), Affinity::Downstream),
        );
        let geometry = selection.geometry(&layout);
        env.with_name(case)
            .render_and_check_snapshot(&layout, None, &geometry);
    }
}

/// The text of each line of `layout`, broken at every opportunity.
fn line_texts(layout: &mut Layout<ColorBrush>, text: &str) -> Vec<String> {
    layout.break_all_lines(Some(0.));
    layout
        .lines()
        .map(|line| text[line.text_range()].into())
        .collect()
}

/// The text of each line of `text` with a box at each U+FFFC, broken at every opportunity.
fn line_texts_with(
    env: &mut TestEnv,
    text: &str,
    break_before: Option<bool>,
    break_after: Option<bool>,
) -> Vec<String> {
    let mut builder = env.ranged_builder(text);
    for (index, _) in text.match_indices('\u{FFFC}') {
        builder.push_inline_box(InlineBox {
            break_before,
            break_after,
            ..inline_box(index)
        });
    }
    line_texts(&mut builder.build(text), text)
}

#[test]
fn inline_box_break_conditions() {
    let mut env = TestEnv::new(test_name!(), None);
    let text = "ab\u{FFFC}cd";
    let mut lines = |before, after| line_texts_with(&mut env, text, before, after);
    assert_eq!(lines(Some(true), Some(true)), ["ab", "\u{FFFC}", "cd"]);
    assert_eq!(lines(Some(false), Some(true)), ["ab\u{FFFC}", "cd"]);
    assert_eq!(lines(Some(true), Some(false)), ["ab", "\u{FFFC}cd"]);
    assert_eq!(lines(Some(false), Some(false)), ["ab\u{FFFC}cd"]);
}

/// Without a break condition, an inline box follows UAX #14 LB20, so the text around it can
/// still suppress a break.
#[test]
fn inline_box_without_break_conditions_follows_the_text() {
    let mut env = TestEnv::new(test_name!(), None);
    let mut lines = |text, after| line_texts_with(&mut env, text, None, after);
    assert_eq!(lines("ab\u{FFFC}cd", None), ["ab", "\u{FFFC}", "cd"]);
    // UAX #14 LB13: no break before a full stop.
    assert_eq!(lines("ab\u{FFFC}.", None), ["ab", "\u{FFFC}."]);
    assert_eq!(lines("ab\u{FFFC}.", Some(true)), ["ab", "\u{FFFC}", "."]);
}

/// Between two adjacent inline boxes, suppressing the break wins.
#[test]
fn adjacent_inline_boxes_break_only_if_both_allow_it() {
    let mut env = TestEnv::new(test_name!(), None);
    let text = "\u{FFFC}\u{FFFC}";
    let mut lines = |first_after, second_before| {
        let mut builder = env.ranged_builder(text);
        builder.push_inline_box(InlineBox {
            break_after: first_after,
            ..inline_box(0)
        });
        builder.push_inline_box(InlineBox {
            id: 1,
            break_before: second_before,
            ..inline_box(3)
        });
        line_texts(&mut builder.build(text), text)
    };
    assert_eq!(lines(Some(true), Some(true)), ["\u{FFFC}", "\u{FFFC}"]);
    assert_eq!(lines(Some(true), Some(false)), [text]);
    assert_eq!(lines(Some(false), Some(true)), [text]);
}

#[test]
#[should_panic(expected = "break conditions are not allowed to change")]
fn inline_box_break_conditions_cannot_be_edited() {
    let mut env = TestEnv::new(test_name!(), None);
    let text = "ab\u{FFFC}cd";
    let mut builder = env.ranged_builder(text);
    builder.push_inline_box(inline_box(2));
    let mut layout = builder.build(text);
    layout.edit_inline_box(0, |inline_box| inline_box.break_before = Some(false));
}
