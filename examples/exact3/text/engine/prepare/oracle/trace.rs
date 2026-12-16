struct UnsafeSpaces;
impl Shaper for UnsafeSpaces {
    fn shape(&mut self, req: &exact_layout::ShapeRequest<'_>) -> exact_layout::ShapedRun {
        let mut r=DeterministicShaper::default().shape(req);
        for v in r.unsafe_to_break.as_mut().unwrap().iter_mut().skip(1) { *v=true; }
        r
    }
    fn metrics(&mut self, font: FontId) -> exact_layout::FontMetrics {
        DeterministicShaper::default().metrics(font)
    }
    fn fallback(&mut self,text:&str,style:&FontStyle,lang:exact_layout::Lang)->Vec<(Range<usize>,FontId)> {
        DeterministicShaper::default().fallback(text,style,lang)
    }
    fn word_boundaries(&mut self,_:&str,_:exact_layout::Lang)->Option<exact_layout::Segmentation>{None}
    fn capabilities(&self)->exact_layout::ShaperCapabilities {DeterministicShaper::default().capabilities()}
}
for mode in [WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces] {
    for text in ["a b c", "x\nאב", "a\tb", "abc abc  ", "   a  ","a\u{ad}  b",&"a ".repeat(525)] {
        let p=Prepared::prepare(&Items::plain(text),&[TextStyle{white_space:mode,unicode_bidi:UnicodeBidi::Plaintext,..Default::default()}],
            Settings::default(), &mut UnsafeSpaces,None).unwrap();
        emit(&[p.rare.is_some() as u32,p.plain_prefix_header as u32,p.all_breaks_prefix_exact as u32,
            p.soft_breaks_prefix_exact as u32,p.default_base as u32,p.trim_start.len() as u32,p.trim_end.len() as u32]);
        for (i,x) in p.prefix.iter().enumerate() {
            emit(&[x.to_bits() as u32,(x.to_bits()>>32) as u32,p.base_at(i) as u32,p.trim_start_at(i)as u32,p.trim_end_at(i)as u32]);
        }
        for b in p.breaks.iter(){emit(&[b.byte,b.kind as u32]);}
        for h in p.spaced_hyphens(){emit(&[h.width.to_bits()as u32,(h.width.to_bits()>>32)as u32]);}
        for r in p.break_space_items(){ emit(&[r.start as u32,r.end as u32]); }
        for (i,t) in p.tabs(){ emit(&[*i as u32,(t.interval.to_bits()>>32) as u32]); }
    }
}
for raw in ["", "aa\u{ad}   bbb\u{ad}  c\u{ad}","א\u{ad} xyz", &"ab ".repeat(40)] {
    let p=Prepared::prepare(&Items::plain(raw),&[TextStyle{white_space:WhiteSpace::PreWrap,..Default::default()}],
        Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
    for end in 0..=p.flow.cells.len() {
        emit(&[p.spaced_hyphen(0,end).map_or(u32::MAX,|h|h.cell as u32)]);
    }
    for i in 0..=p.breaks.len()+1 {
        for f in [BreakFilter::Layout,BreakFilter::MinContent,BreakFilter::MaxContent] {
            emit(&[p.next_filtered_break(i,f) as u32]);
        }
    }
}
