fn look_frame(report: &LookReport,target: &LookTarget)->Vec<u8>{
    fn key(buf:&mut Vec<u8>,tag:u8,a:u32,b:u32,bytes:&[u8]){
        buf.extend((u32::try_from(bytes.len()).unwrap().checked_add(9).expect("owner key too long")).to_le_bytes());
        buf.push(tag);
        buf.extend(a.to_le_bytes());
        buf.extend(b.to_le_bytes());
        buf.extend(bytes);
    }
    fn owner(buf:&mut Vec<u8>,value:&Owner){
        match value {
            Owner::Entity(e)=>key(buf,0,e.index,e.generation,&[]),
            Owner::Instance{scope,key:bytes}=>key(buf,1,scope.0,scope.1,bytes),
        }
    }
    let mut buf=Vec::new();
    for n in [report.pixels[0],report.pixels[1],u32::try_from(report.rejected.len()).expect("length exceeds field width"),u32::try_from(report.seen.len()).expect("length exceeds field width")]{
        buf.extend(n.to_le_bytes());
    }
    #[allow(unreachable_patterns)]
    match target {
        LookTarget::Entity(e)=>key(&mut buf,0,e.index,e.generation,&[]),
        LookTarget::Instance{scope,key:bytes}=>key(&mut buf,1,scope.0,scope.1,bytes),
        _=>unreachable!(),
    }
    for row in &report.rejected { owner(&mut buf,&row.owner); }
    for row in &report.seen {
        owner(&mut buf,&row.owner);
        for x in row.placed.rect {buf.extend(x.to_le_bytes());}
        buf.extend(row.placed.depth.to_le_bytes());
        buf.extend(row.placed.layer.to_le_bytes());
    }
    buf
}
