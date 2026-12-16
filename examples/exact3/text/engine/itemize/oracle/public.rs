
#[test]
fn te_itemize_public() {
    let mut style = exact_layout::TextStyle::default();
    style.font.font = exact_layout::FontId(17);
    style.font.size = 12.5;
    style.lang = exact_layout::Lang(9);
    style.font.features = exact_layout::FeatureSetId(8);
    let s = crate::shaping::block_ellipsis(&style,u64::MAX);
    let hidden: Vec<_> = "ab\u{ad}\u{202a}א".chars().map(crate::shaping::hidden).collect();
    println!("PUBLIC {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", s.paragraph.as_str(),
        s.context,s.target,s.font,s.features,s.lang,s.script,s.level,s.metric_revision,hidden);
}
