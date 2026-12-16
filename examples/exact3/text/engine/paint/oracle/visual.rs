let mut seed=19u32;
for direction in [Direction::Ltr,Direction::Rtl] {
    for align in [TextAlign::Start,TextAlign::End,TextAlign::Left,TextAlign::Right,TextAlign::Center,TextAlign::Justify] {
        let style=TextStyle{white_space:WhiteSpace::BreakSpaces,text_align:align,..Default::default()};
        let p=Prepared::new(&Items::plain("  X   XXX"),&[style],Settings{direction,..Default::default()},&mut DeterministicShaper{em:1.}).unwrap();
        for (i,available) in [5.984374,5.984375,6.,6.125,9.25,12.5].into_iter().enumerate() {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut b=*p.breaks.last().unwrap();
            b.kind=[BreakKind::Soft,BreakKind::Emergency,BreakKind::Forced,BreakKind::End][i%4];
            let mut job=PaintJob::new(p.as_ref(),0,b,LayoutUnit::ZERO,1.25,available);
            job.used=6.;
            job.x=7.25+f64::from(seed%17)/8.;
            job.leading_end=2;
            job.leading_width=2.;
            job.spaces=4;
            job.skipped_space=0;
            let mut row=vec![p.base_at(0) as u32,align as u32,b.kind as u32];
            let mut values=vec![job.x,available];
            job.start_visual(p.as_ref());
            row.extend([job.content_fits as u32,job.justification_edges.is_some() as u32]);
            values.extend([job.used,job.share,job.aligned,job.x,job.pen_gap]);
            values.extend(job.justification_edges.unwrap_or_default());
            for v in values {row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}
            emit(&row);
        }
    }
}
