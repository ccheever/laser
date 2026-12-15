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
    let mut view=vec![1u8,5,0,0,0,0];
    view.extend([0f32,0.,45.,67.].into_iter().flat_map(f32::to_le_bytes));
    let mut zero=view.clone();
    zero[14..18].fill(0);
    let valid=lower_diagram_leaf(&v,Some(&d)).unwrap();
    println!("pub fn test_sh_leaf() -> bool:\n\tvar b: FixedArray[u8,65536]=fixed_new()");
    for (ast,pt,bold) in [(&math[..],8.,false),(&math,120.,true),(&math,18.,false),(&math,0.,false),(&[][..],12.,false)] {
        let (e,w)=expected(lower_math_leaf(ast,pt,bold));
        println!("\tif not sh_check(answer: sh_math(ast: {}, pt: {pt:?}, bold: {bold}, edit b: b.as_mut_slice()), b: b.as_slice(), code: {e}, want: {w}): return false",literal(ast));
    }
    for (wire,s) in [(&v[..],None),(&v[..],Some(&d[..])),(&v,Some(&d[..10])),(&v[..4],None),(&v[..4],Some(&d[..10])),(&v,Some(&d[..18])),(&view,None),(&zero,None)] {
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
    println!("\treturn true\npub fn test_sh_node() -> bool:\n\tvar b: FixedArray[u8,65536]=fixed_new()\n\tvar a: FixedArray[u64,8]=fixed_new()");
    for (kind,parts) in [(15,vec![(1,&math[..]),(1,&[][..])]),(16,vec![(3,&d[..]),(2,&v[..]),(2,&[]),(3,&[])])] {
        let mut data=Vec::new();
        for (i,(tag,s)) in parts.into_iter().enumerate() {
            println!("\ta[{}]={tag}\n\ta[{}]={}",i*2,i*2+1,data.len() as u64|((s.len() as u64)<<32));
            data.extend_from_slice(s);
        }
        let want=if kind==15 {lower_math_leaf(&math,18.,false).unwrap()} else {valid.clone()};
        println!("\tif not sh_check(answer: sh_leaf(kind: {kind},attrs: a.as_slice(),data: {},pt: 18.0,edit b: b.as_mut_slice()),b: b.as_slice(),code: 0,want: {}): return false",literal(&data),literal(&want));
    }
    println!("\treturn sh_leaf(kind: 16,attrs: a.as_slice(),data: b\"\",pt: 1.0,edit b: b.as_mut_slice())==3");
}
