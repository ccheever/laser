fn tokens_cases(){
    use tokens::*;
    fn descriptor<K>(s:&'static str,kind:u32) {
        let t=tokens::Token::<K>::new(s);
        let ids=vec!["", "space.md","a","雪","text","0"];
        let index=ids.iter().position(|x|*x==s).unwrap() as u32;
        let mut x=index.to_le_bytes().to_vec();x.extend(kind.to_le_bytes());
        let mut out=(ids.iter().position(|x|*x==t.name).unwrap() as u32).to_le_bytes().to_vec();
        out.extend(kind.to_le_bytes());row_bytes(28,s,&x,out);
    }
    for s in ["","a","space.md","雪","text","0"]{
        descriptor::<tokens::Color>(s,0);descriptor::<tokens::Length>(s,1);
        descriptor::<tokens::Number>(s,2);descriptor::<tokens::Type>(s,3);
    }
    for (size,weight,italic,line_height,family) in [(16.,400,false,Some(1.2),Some(0)),(-0.,0,true,None,None),(2.5,u16::MAX,true,Some(0.),Some(u16::MAX))]{
        let f=Font{size,weight,italic,line_height,family};
        let mut x=vec![];
        for v in [size.to_bits(),weight as u64,italic as u64,line_height.map_or(0,|_|1),family.map_or(0,|n|1+n as u64)]{x.extend(v.to_le_bytes())}
        let mut out=vec![];
        for v in [f.size.to_bits(),f.weight as u64,f.italic as u64,f.line_height.map_or(0,|_|1),f.family.map_or(0,|n|1+n as u64)]{out.extend(v.to_le_bytes())}
        row_bytes(29,"",&x,out);
    }
}
