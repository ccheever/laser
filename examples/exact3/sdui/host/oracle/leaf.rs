fn literal(b:&[u8])->String {
    let mut s=String::from("b\"");
    for v in b {s.push_str(&format!("\\x{v:02x}"))}
    s.push('"');
    s
}
fn expected(r:Result<Vec<u8>,exact_sdui_wire::WireError>)->(u32,String) {
    match r { Ok(v)=>(0,literal(&v)), Err(e)=>(e as u32+1,literal(&[])) }
}
fn leaf() {
    use exact_sdui_wire::math_layout::*;
    let v=[0;6];
    let d=encode_diagram_labels(123.,99.,&[DiagramLabelRun{x:1.,y:2.,width:3.,height:4.,text:"日".into()}]).unwrap();
    let math=encode_math_ast(&MathBox::Frac{num:Box::new(MathBox::Ident("x".into())),den:Box::new(MathBox::Number("25".into()))}).unwrap();
    let valid=lower_diagram_leaf(&v,Some(&d)).unwrap();
    println!("pub fn test_sh_leaf() -> bool:\n\tvar b: FixedArray[u8,65536]=fixed_new()");
    for (ast,pt,bold) in [(&math[..],8.,false),(&math,120.,true),(&math,18.,false),(&math,0.,false),(&[][..],12.,false)] {
        let (e,w)=expected(lower_math_leaf(ast,pt,bold));
        println!("\tif not sh_check(answer: sh_math(ast: {}, pt: {pt:?}, bold: {bold}, edit b: b.as_mut_slice()), b: b.as_slice(), code: {e}, want: {w}): return false",literal(ast));
    }
    for (wire,s) in [(&v[..],None),(&v[..],Some(&d[..])),(&v,Some(&d[..10])),(&v[..4],None)] {
        let (e,w)=expected(lower_diagram_leaf(wire,s));
        println!("\tif not sh_check(answer: sh_diagram(wire: {}, spec: {}, present: {}, edit b: b.as_mut_slice()), b: b.as_slice(), code: {e}, want: {w}): return false",literal(wire),literal(s.unwrap_or_default()),s.is_some());
    }
    println!("\treturn true\npub fn test_sh_sdv() -> bool:");
    let mut bad=Vec::from(&valid[..22]);
    bad[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut cases=vec![bad,valid.clone(),[valid.clone(),vec![0]].concat()];
    for i in 0..valid.len() {
        cases.push(valid[..i].to_vec());
        let mut changed=valid.clone();
        changed[i]^=0xff;
        cases.push(changed);
    }
    for i in [4,8,24,28,32,36,40] {
        for f in [0.,-1.,f32::INFINITY,f32::NAN] {
            let mut b=valid.clone();
            b[i..i+4].copy_from_slice(&f.to_le_bytes());
            cases.push(b);
        }
    }
    for b in cases {
        let code=decode_sdv1(&b).err().map_or(0,|e|e as u32+1);
        println!("\tif not sh_roundtrip(b: {}, code: {code}): return false",literal(&b));
    }
    println!("\treturn true");
}
