
// Run only after the untouched suites. Print stock and linked outcomes
// for public predicates and private cursors that the main path bypasses.
#[cfg(test)]
#[test]
fn te_witness_native() {
    let mut state=crate::grapheme::GraphemeState::default();
    let mut parts=crate::work::Parts::default();
    for value in 0..257 {parts.push(value);}
    let mut values=Vec::<u32>::new();
    for c in "a\u{301}א\n\u{2029}👩‍🎨".chars() {
        values.push(state.advance(c) as u32);
        values.push(crate::linebreak::mandatory(exact_text_tables::line_break_class(c))as u32);
    }
    for _ in 0..258 {values.push(parts.pop().unwrap_or(u32::MAX));}
    use crate::items::ItemKind;
    for kind in [ItemKind::Tab, ItemKind::ForcedBreak, ItemKind::BidiControl('\u{200e}'),
                 ItemKind::BidiControl('\u{2067}'), ItemKind::Text] {
        values.push(kind.glyphless_interval() as u32);
        values.push(kind.place() as u32);
    }
    // Reopen the same depths with fresh generations. Cloning an open
    // prefix must retain its depth, even after a previous deeper loan.
    let mut nested = crate::items::Items::default();
    let z = exact_layout::LayoutUnit::ZERO;
    for generation in 0..6 {
        for index in 0..4 {
            let node = exact_layout::NodeKey { index, generation };
            nested.push(ItemKind::InlineBoxStart {
                node, direction: exact_layout::Direction::Ltr, continuation: false,
                padding_start: z, border_start: z, margin_start: z,
                vertical_align: Default::default(), paint_only: generation % 2 == 0,
            }, 0..0, 0);
            if index == 1 {
                nested = nested.clone();
            }
        }
        for index in (0..4).rev() {
            let node = exact_layout::NodeKey { index, generation };
            nested.push(ItemKind::InlineBoxEnd {
                node, padding_end: z, border_end: z, margin_end: z,
            }, 0..0, 0);
        }
        values.push(nested.items().len() as u32);
        match nested.items()[nested.items().len() - 5].kind {
            ItemKind::EmptyInline { decorated } => {
                assert_eq!(decorated, generation % 2 != 0);
                values.push(decorated as u32);
            }
            _ => panic!("missing empty inline"),
        }
    }
    let styles=[exact_layout::TextStyle::default()];
    // Adjacent fragments may have unrelated source coordinates.
    let mut segments = crate::items::Items::default();
    segments.push_text("a ", 99, 0);
    segments.push_text(" b", 2, 0);
    let collapsed = crate::whitespace::phase_one(&segments, &styles);
    let mapped = std::ops::Range { start: 100, end: 3 };
    assert_eq!(collapsed.text, "a b");
    assert_eq!(collapsed.source(1), mapped);
    let mut tagged = crate::items::Items::default();
    tagged.push(ItemKind::Tab, mapped.clone(), 0);
    assert_eq!(tagged.items()[0].source, mapped);
    let mut flow=crate::whitespace::phase_one(&crate::items::Items::plain("text"),&styles);
    assert!(matches!(flow.cell_kind(0), ItemKind::Text));
    values.push(flow.styles_valid(&styles)as u32);
    values.push(flow.styles_valid(&[])as u32);
    let mut open = nested.items()[0].clone();
    open.bytes = 1..1;
    let mut close = nested.items()[5].clone();
    close.bytes = 1..1;
    flow.edges = vec![close.clone(), open];
    assert!(!flow.same_text_item(0, 2));
    assert!(flow.opens_inline_at(1));
    values.push(flow.edges_at(1).count() as u32);
    values.push(flow.opening_decorations_at(1).next().unwrap() as u32);
    values.push(flow.resumes_outer_text_at(1) as u32);
    values.push(flow.same_text_item(1, 2) as u32);
    flow.edges = vec![close.clone()];
    assert!(flow.resumes_outer_text_at(1));
    values.push(flow.resumes_outer_text_at(1) as u32);
    values.push(flow.opens_inline_at(1) as u32);
    values.push(flow.same_text_item(0, 1) as u32);
    // A public replacement can carry a full-width key. Exercise the same
    // typed iterator and continuity checks as the compact representation.
    let mut wide = nested.items()[0].clone();
    wide.bytes = usize::MAX..usize::MAX;
    flow.edges = vec![close, wide];
    assert!(!flow.same_text_item(0, 1));
    assert!(flow.same_text_item(1, 2));
    values.push(flow.edges_at(usize::MAX).count() as u32);
    values.push(flow.opening_decorations_at(usize::MAX).next().unwrap() as u32);
    values.push(flow.same_text_item(0, 1) as u32);
    values.push(flow.same_text_item(1, 2) as u32);
    for safe in [crate::shaping::SafeBits::Inline(0x8000_0000_0000_0001),crate::shaping::SafeBits::Heap(vec![1,2].into_boxed_slice())] {
        for i in [0,1,62,63,64,65,127,128] {values.push(safe.is_safe(i) as u32);}
    }
    println!("TE_NATIVE {:?}",values);
}

#[cfg(test)]
#[test]
fn te_witness_native_parts() {
    // A pop can empty the tail without retiring a full preceding page.
    let mut parts = crate::work::Parts::<u32>::default();
    assert_eq!(parts.last(), None);
    for value in 0..257 {
        parts.push(value);
    }
    assert_eq!(parts.last(), Some(&256));
    *parts.last_mut().unwrap() = 700;
    *parts.get_mut(255) = 600;
    assert_eq!(parts.pop(), Some(700));
    assert_eq!(parts.len(), 256);
    assert_eq!(parts.last(), None);
    assert_eq!(parts.last_mut(), None);
    assert_eq!(parts.pop(), Some(600));
    assert_eq!(parts.last(), Some(&254));
    *parts.get_mut(0) = 500;
    assert_eq!(parts.iter().next(), Some(&500));
}
