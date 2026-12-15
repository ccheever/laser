fn flags(seeds:Seeds, sampling:Sampling)->u32 {
    let mut value=if sampling==Sampling::Linear {4}else{0};
    for (i,seed) in [Seed::NoBorder,Seed::BorderAroundFile,Seed::LayerUnchecked,Seed::RefusedAfterHeld,Seed::NoBleed,Seed::BleedInSource,Seed::PaletteHeld].into_iter().enumerate() {
        value|=u32::from(seeds.has(seed))<<(3+i);
    }
    value
}

fn unpack(row:&[u32])->Rect{
    Rect{name:row[0] as u64|((row[1] as u64)<<32),x:row[2],y:row[3],w:row[4],h:row[5],pivot:[row[6] as i32,row[7] as i32]}
}

pub fn plan(size:[u32;2],s:&Settings,sampling:Sampling,layer:u32,seeds:Seeds)->Result<Plan,Fault>{
    let [w,h]=size;
    let [cols,rows]=s.grid.unwrap_or([1,1]);
    let flag=flags(seeds,sampling)|u32::from(s.grid.is_some())|(u32::from(s.whole.is_some())<<1);
    let mut header=[w,h,cols,rows,flag,layer,0,0,0,0];
    let mut names=Vec::new();
    let mut cells=Vec::new();
    for (name,[x,y,a,b],[dx,dy]) in &s.rects {
        let start=names.len() as u32;
        names.extend_from_slice(name.as_bytes());
        cells.extend([start,names.len() as u32,*x,*y,*a,*b,*dx as u32,*dy as u32,0,0]);
    }
    let mut extent=[0;3];
    let result=ab_bridge::ab_plan(&mut header,&names,&mut cells,&mut extent).unwrap();
    let [ew,eh,reserve]=extent;
    if reserve!=0 {
        let _=Vec::<u8>::new().try_reserve_exact(usize::try_from(reserve).unwrap_or(usize::MAX));
    }
    match result {
        0=>Ok(Plan{size:[header[6],header[7]],sampling,border:header[8],grid:cells.is_empty().then_some([cols,rows]),
            file:size,named:cells.chunks_exact(10).map(|r|(unpack(r),[r[8],r[9]])).collect()}),
        1=>Err(settings_fault("is cut both by `rect` and by `grid` or `tiles`/`glyphs`; keep one".into())),
        2=>Err(settings_fault(format!("has `rect \"{}\"` outside its {w} by {h} pixels, or empty",s.rects[header[9] as usize].0))),
        3=>Err(settings_fault(format!("is {w} by {h} pixels, which `grid {cols} {rows}` does not divide"))),
        4=>Err(Fault::new("A-layout",format!("is {ew} by {eh} pixels laid out, larger than a layer of {layer} (the manifest's `layer {layer}`)"),
            "cut the picture smaller, or write a larger `layer` in the manifest")),
        5=>Err(settings_fault(format!("is {ew} by {eh} pixels laid out, more than a picture may be"))),
        _=>unreachable!(),
    }
}

pub fn lay(img:Image,plan:&Plan,seeds:Seeds)->Result<Laid,Fault>{
    let [cols,rows]=plan.grid.unwrap_or([0,0]);
    let [w,h]=plan.size;
    let header=[img.width,plan.file[1],cols,rows,flags(seeds,plan.sampling),0,w,h,plan.border,0];
    let mut cells=plan.named.iter().flat_map(|(r,[x,y])|[r.name as u32,(r.name>>32) as u32,
        r.x,r.y,r.w,r.h,r.pivot[0] as u32,r.pivot[1] as u32,*x,*y]).collect::<Vec<_>>();
    let mut source=img.rgba;
    let mut sheet=Vec::new();
    let mut n=ab_bridge::ab_lay(&header,&mut cells,&mut source,&mut sheet).unwrap();
    if plan.border!=0 && n>0 {
        if sheet.try_reserve_exact(usize::try_from(n).unwrap_or(usize::MAX)).is_err() {
            return Err(settings_fault(format!("is {w} by {h} pixels laid out, more than this machine can hold")));
        }
        sheet.resize(n as usize,0);
        n=ab_bridge::ab_lay(&header,&mut cells,&mut source,&mut sheet).unwrap();
        assert_eq!(n as usize,sheet.len());
    }
    Ok(Laid{size:plan.size,sampling:plan.sampling,border:plan.border,grid:plan.grid,
        rects:cells.chunks_exact(10).map(unpack).collect(),pixels:if plan.border==0{source}else{sheet}})
}
