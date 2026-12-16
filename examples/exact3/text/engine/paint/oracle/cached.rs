for (dir,text) in [(Direction::Ltr,"abcde"),(Direction::Rtl,"אבגדה")] {
    for align in [TextAlign::Start,TextAlign::End,TextAlign::Left,TextAlign::Right,TextAlign::Center,TextAlign::Justify] {
        let style=TextStyle{text_align:align,..Default::default()};
        let mut shaper=DeterministicShaper{em:3.125};
        let prep=Prepared::new(&Items::plain(text),&[style],Settings{direction:dir,..Default::default()},&mut shaper).unwrap();
        let p=prep.as_ref();
        let style=&p.styles[0];
        let b=*p.breaks.last().unwrap();
        let n=p.flow.cells.len();
        let slice=check_simple_ltr(p,0,n,0,n,b,shaper.capabilities()).unwrap();
        let CachedRunSlices::Single(r,ref idx)=slice.runs else {panic!()};
        let run=&p.runs[r];
        let root=extents(p.strut,style);
        let font=extents(p.run_metrics(r),style);
        for available in [10.,15.625,21.125] {
            let mut job=PaintJob::new(p,0,b,LayoutUnit::ZERO,1.25,available);
            let Some(Poll::Ready((line,used)))=job.try_paint_simple_ltr(p,&mut shaper,&mut Budget::new(1)) else {panic!()};
            let mut row=vec![slice.base as u32,align as u32,n as u32,idx.len()as u32,b.byte,
                line.origin.raw()as u32,line.used.raw()as u32,line.baseline.raw()as u32,line.height.raw()as u32];
            for v in [available,root.above,root.below,font.above,font.below,used]{
                row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);
            }
            for i in 0..n {
                row.extend([p.flow.byte(i)as u32,p.flow.cells[i].ch()as u32,p.flow.source_start(i)as u32,
                    p.flow.source_end(i)as u32,p.bidi.level(i).unwrap().into()]);
            }
            for (g,placed) in run.glyphs[idx.clone()].iter().zip(&line.glyphs){
                row.extend([g.cluster,g.advance.to_bits(),placed.source.start as u32,placed.source.end as u32,placed.inline.raw()as u32]);
            }
            emit(&row);
        }
    }
}
