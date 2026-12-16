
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
    let styles=[exact_layout::TextStyle::default()];
    let flow=crate::whitespace::phase_one(&crate::items::Items::plain("text"),&styles);
    values.push(flow.styles_valid(&styles)as u32);
    values.push(flow.styles_valid(&[])as u32);
    for safe in [crate::shaping::SafeBits::Inline(0x8000_0000_0000_0001),crate::shaping::SafeBits::Heap(vec![1,2].into_boxed_slice())] {
        for i in [0,1,62,63,64,65,127,128] {values.push(safe.is_safe(i) as u32);}
    }
    println!("TE_NATIVE {:?}",values);
}
