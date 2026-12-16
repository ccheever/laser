let mut seed=716u32;
for case in 0..28 {
    let offsets:Vec<u32>=match case {
        0=>vec![],1=>vec![2],2=>vec![2,3,7],3=>vec![2,2,2,8,8],
        4=>vec![2,3,8,3,7,2],_ => (0..case).map(|_|{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            2+((seed>>16)%8)
        }).collect()
    };
    for rtl in [false,true] {
        let mut input=offsets.clone();
        if rtl { input.reverse(); }
        let run=Run{bytes:2..10,level:BidiLevel(rtl as u8),script:exact_text_tables::Script::Arabic,font:FontId(1),style:0};
        let glyphs=input.iter().map(|&cluster|Glyph{id:0,advance:1.,x_offset:0.,y_offset:0.,cluster}).collect();
        let reply=ShapedRun{glyphs,font:FontId(2),unsafe_to_break:Some(vec![false;32].into()),unsafe_to_concat:Some((0..32).map(|i|i%3==0).collect())};
        let cache=CachedRun::new(run,reply);
        let clusters=cache.clusters.as_deref().unwrap_or_default();
        let mut row=vec![rtl as u32,input.len() as u32,clusters.len() as u32];
        row.extend(input);
        row.extend(clusters);
        for b in 0..=11 {row.extend([cache.cluster_start(b)as u32,cache.safe_at(b) as u32]);}
        if case<4 {
            for b in 2..10 {
                let r=cache.glyph_range(b..b+1);
                row.extend([r.start as u32,r.end as u32]);
            }
        }
        emit(&row);
    }
}
for bits in 0..64 {
    let cache=CachedRun{run:Run{script:exact_text_tables::Script::Latin,bytes:2..10,font:FontId(0),level:BidiLevel(0),style:0},glyphs:Box::default(),font:FontId(0),safe:SafeBits::AllSafe,clusters:Some(vec![2,3,8,10].into())};
    let edges=Edges{join_start:bits&1!=0,join_end:bits&2!=0,hyphen:bits&4!=0};
    let joining=if bits&8!=0 {Joining::WholeRun}else{Joining::VirtualJoiner};
    let caps=ShaperCapabilities{range_in_context:false,unsafe_to_break:bits&16!=0,unsafe_to_concat:bits&32!=0};
    match cache.line_source(&TextStyle::default(),3..8,joining,edges,caps) {
        LineSource::Cached(_)=>emit(&[2,bits,0,3,8,bits&7]),
        LineSource::Shape(s)=>emit(&[2,bits,if s.target==s.selected{2}else{1},s.target.start as u32,s.target.end as u32,s.edges.join_start as u32+2*s.edges.join_end as u32+4*s.edges.hyphen as u32])
    }
}
