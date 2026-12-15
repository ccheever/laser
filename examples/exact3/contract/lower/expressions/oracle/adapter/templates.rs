    let mut rows=Vec::new();
    let mut bytes=Vec::new();
    for part in parts {
        let row=match part {
            TemplatePart::Text(s)|TemplatePart::Expr(Expr::Str(s,_))=>{
                let at=bytes.len();
                bytes.extend_from_slice(s.as_bytes());
                [u32::from(matches!(part,TemplatePart::Expr(_))),u32::try_from(at).expect("projection exceeds u32"),u32::try_from(s.len()).expect("projection exceeds u32")]
            }
            TemplatePart::Expr(Expr::Number(n,_))=>[2,n.to_bits() as u32,(n.to_bits()>>32) as u32],
            _=>[3,0,0]
        };
        rows.extend(row);
    }
    let mut text=vec![0;bytes.len()+1];
    loop {
        let request=cl_ffi::cl_expr_template(&rows,&bytes,&mut text).unwrap();
        match request>>32 {
            0=>{
                let s=std::str::from_utf8(&text[..request as usize]).unwrap();
                asm.str(l.b.str(s));
                return Ok(Ty::String)
            }
            1=>break,
            2=>text.resize(text.len()*2,0),
            _=>panic!("invalid template projection")
        }
    }
    for (i,p) in parts.iter().enumerate() {
        let string=match p{
            TemplatePart::Text(s)=>{asm.str(l.b.str(s));true}
            TemplatePart::Expr(e)=>compile(l,asm,e,scope,locals)?.is_string(),
        };
        let flags=cl_ffi::cl_expr_template_part(u32::try_from(i).expect("projection exceeds u32"),string).unwrap();
        if flags&1!=0 {asm.call(Stdlib::ToString);}
        if flags&2!=0 {asm.simple(Opcode::Concat);}
    }
    Ok(Ty::String)
}
