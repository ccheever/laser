fn image_events(e: &Expr, dst: &mut Vec<u8>) {
    fn text(dst: &mut Vec<u8>, tag: u8, s: &str) {
        dst.push(tag);
        dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        dst.extend(s.as_bytes());
    }
    match e {
        Expr::Str(s,_)=>text(dst,1,s),
        Expr::Ternary(_,yes,no,_)=>{
            dst.push(2);
            image_events(yes,dst);
            image_events(no,dst);
        }
        Expr::Template(parts,_)=>{
            dst.push(3);
            dst.extend(u32::try_from(parts.len()).unwrap().to_le_bytes());
            for part in parts {
                match part {
                    TemplatePart::Text(s)=>text(dst,4,s),
                    TemplatePart::Expr(_)=>dst.push(5),
                }
            }
        }
        _=>dst.push(0),
    }
}
