#[test]
fn te_itemize_public() {
    let mut style = exact_layout::TextStyle::default();
    style.font.font = exact_layout::FontId(17);
    style.font.size = 12.5;
    style.lang = exact_layout::Lang(9);
    style.font.features = exact_layout::FeatureSetId(8);
    let s = crate::shaping::block_ellipsis(&style, u64::MAX);
    let hidden: Vec<_> = "ab\u{ad}\u{202a}א"
        .chars()
        .map(crate::shaping::hidden)
        .collect();
    println!(
        "PUBLIC {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        s.paragraph.as_str(),
        s.context,
        s.target,
        s.font,
        s.features,
        s.lang,
        s.script,
        s.level,
        s.metric_revision,
        hidden
    );
}

#[test]
fn te_itemize_public_context() {
    let paragraph = crate::itemize::Itemization {
        runs: vec![],
        committed_through: 0,
        edges: vec![],
        boxes: vec![],
        contexts: vec![Some(3), None, Some(0)],
    };
    assert_eq!(paragraph.context(0), Some(3));
    assert_eq!(paragraph.context(1), None);
    assert_eq!(paragraph.context(2), Some(0));
    assert_eq!(paragraph.context(3), None);
    assert_eq!(paragraph.context(usize::MAX), None);
}
