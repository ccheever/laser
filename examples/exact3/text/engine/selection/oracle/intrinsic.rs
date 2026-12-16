for (text,em) in [("XXX XXXX",7.2),("XXXX XXX",7.2),("abc",1.004),("abc",1.006),
                  ("a b",1.015625),("a b",1.016),("אבג",1.),("a b",0.)] {
    for spacing in [0,1,-2] {
        let mut host=DeterministicShaper {em};
        let style=TextStyle {letter_spacing:LayoutUnit::from_raw(spacing),
            word_spacing:LayoutUnit::from_raw(2*spacing),..Default::default()};
        let p=Prepared::new(&Items::plain(text),&[style],Settings::default(),&mut host).unwrap();
        let [cache]=p.runs.as_slice() else {panic!()};
        for start in 0..p.flow.cells.len() {
            for end in start+1..=p.flow.cells.len() {
                let first=p.trim_start_at(start);
                let last=p.trim_end_at(end);
                let measured=unit(p.prefix[last]-p.prefix[first],Rounding::Ceil);
                for used in [measured,measured+LayoutUnit::from_raw(1)] {
                    let mut row=vec![0,used.raw()as u32,p.flow.byte(first)as u32,p.flow.byte(last)as u32,
                        cache.run.bytes.start as u32,cache.run.bytes.end as u32,cache.run.level.0 as u32,
                        p.te_minimum_libm(start,end,used).raw()as u32,
                        p.minimum_segment_width(start,end,used).raw()as u32];
                    for v in [p.prefix[p.flow.index(cache.run.bytes.start)],p.prefix[first],p.prefix[last]] {
                        row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);
                    }
                    emit(&row);
                }
            }
        }
        let end=p.flow.cells.len();
        let b=BreakPoint::new(p.flow.byte(end),BreakKind::End);
        if let Some(x)=p.try_intrinsic_segment(0,end,b,0.,host.capabilities()) {
            let mut row=vec![1,end as u32,cache.glyphs.len()as u32,cache.run.level.0 as u32,
                spacing as u32,(spacing*2)as u32,x.to_bits()as u32,(x.to_bits()>>32)as u32,
                p.flow.byte(end)as u32];
            for c in &p.flow.cells {row.extend([c.byte()as u32,c.ch()as u32]);}
            for g in &cache.glyphs {row.extend([g.cluster,g.advance.to_bits()]);}
            emit(&row);
        }
    }
}
