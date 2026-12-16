for i in 0..n {
    let length=(draw()%13) as usize;
    let mut raw=[k::TePaintPair::default();12];
    let mut glyphs=[Glyph{id:0,advance:0.,cluster:0,x_offset:0.,y_offset:0.};12];
    let rtl=draw()&1!=0;
    let origin=f(i,draw());
    for j in 0..length {
        glyphs[j].cluster=(draw()%4) as u32;
        glyphs[j].advance=small(i+j,draw());
        raw[j]=k::TePaintPair{cluster:glyphs[j].cluster,advance:glyphs[j].advance.to_bits()};
    }
    let stock=te_run(origin,&glyphs[..length],rtl);
    let result=k::te_logical_pen(&raw[..length],origin,rtl).unwrap();
    assert!(same(stock,result),"pen {i} {origin:?} {rtl} {:?} {stock:?} {result:?}",&raw[..length]);
    let mut cache=k::TePaintCache{covered:0,last:2,ascent:f(i+6,draw()),descent:f(i+11,draw()),..Default::default()};
    let above=f(i+17,draw());
    let below=f(i+22,draw());
    let mut slots=[k::TePaintSpan::default()];
    let start=cache.ascent.max(above);
    let end=cache.descent.max(below);
    let seg=k::TePaintSegment{start:0,end:1,valid:1,edges:0};
    assert!(k::te_simple_accept(arm,&mut cache,&mut [],1,0,length as u32,seg,above,below).unwrap());
    assert!(same(start,cache.ascent) && same(end,cache.descent),"extrema {i} {cache:?} {above:?} {below:?}");
    let next=k::TePaintSegment{start:1,end:2,..seg};
    assert!(!k::te_simple_accept(arm,&mut cache,&mut [],2,0,0,next,above,below).unwrap());
    assert!(k::te_simple_accept(arm,&mut cache,&mut slots,2,0,0,next,above,below).unwrap());
    for j in 0..2 { assert_eq!(k::te_simple_span(&cache,&slots,j).unwrap().run,j+1); }
    done+=1;
}
