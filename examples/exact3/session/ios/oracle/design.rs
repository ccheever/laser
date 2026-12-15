pub fn capture(){
    let root=std::env::temp_dir().join(format!("ios-design-{}",std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source=root.join("app.contract");
    fs::write(&source,"component App\n  view\n    text \"a\" color=\"ink\"\n").unwrap();
    let mut current=String::from("forma t\n\ntheme\n  ink = #1d4ed8  scheme=fixed\n");
    fs::write(source.with_extension("forma"),&current).unwrap();
    let original=contract::compile_path(&source).unwrap();
    fs::write(root.join("hello.plan"),original.encode()).unwrap();
    for (i,value) in ["#b91c1c","#b91c1c","#1d4ed8","#1d4ed8"].into_iter().enumerate(){
        let (text,bytes,change)=prepare(&root,&source,Some(&current),"ink",value).unwrap();
        println!("pub fn test_ios_design_{i}() -> bool:\n\tfacets fuel\n\tvar r: FixedArray[u32,4]=fixed_new()");
        let line=current.lines().last().unwrap();
        let status=if change.is_some(){2}else{0};
        println!("\tif ios_change(before: b{current:?}, after: b{text:?}, restores: 1, line: 4, lines: 1, last: {}, edit extent: r.as_mut_slice())!={status}: return false",line.len());
        if let Some(input)=change {
            for (k,x) in input.range.unwrap().iter().enumerate(){
                println!("\tif r[{k}]!={x}: return false");
            }
        }
        println!("\treturn ios_prepare(path: true, held: true, params_failed: false, compile_failed: false, tokens_same: {}, structure_same: true, phase: 2)=={}",text==current,if bytes.is_some(){7}else{0});
        current=text;
    }
    fs::remove_dir_all(&root).unwrap();
}

pub fn capture_plan(){
    let root=std::env::temp_dir().join(format!("ios-encode-{}",std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source=root.join("app.contract");
    fs::write(&source,"component App\n  view\n    text \"a\" color=\"ink\"\n").unwrap();
    for (i,(from,to)) in [("#1d4ed8","#b91c1c"),("#b91c1c","#1d4ed8")].into_iter().enumerate(){
        let current=format!("forma t\n\ntheme\n  ink = {from}  scheme=fixed\n");
        fs::write(source.with_extension("forma"),&current).unwrap();
        let plan=contract::compile_path(&source).unwrap();
        assert_eq!(plan.theme.len(),1);
        let mut input=plan.encode();
        let n=input.len();
        fs::write(root.join("hello.plan"),&input).unwrap();
        let (_,bytes,_)=prepare(&root,&source,None,"ink",to).unwrap();
        let expected=bytes.unwrap();
        let other=Plan::decode(&expected).unwrap();
        let css=other.str(other.theme[0].value);
        input.extend_from_slice(css.as_bytes());
        println!("pub fn test_ios_plan_{i}() -> bool:\n\tfacets fuel");
        println!("\tlet store=b\"{}\"",crate::literal(&input));
        println!("\tvar dst: FixedArray[u8,{}]=fixed_new()\n\tvar scratch: FixedArray[u8,{n}]=fixed_new()",expected.len());
        println!("\tvar rows: FixedArray[u32,5]=fixed_new()\n\tvar entries: FixedArray[u32,4]=fixed_new()\n\tvar order: FixedArray[u32,1]=fixed_new()");
        for publish in [false,true] {
            let count=if publish{expected.len()}else{1};
            println!("\tif ios_plan(store:, original: {n}, publish: {publish}, edit rows: rows.as_mut_slice(), entries: entries.as_slice(), order: order.as_slice(), edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice())!={count}: return false");
            if !publish {
                println!("\tif rows[1]!=3 or not store.eq_at(rows[0],b\"ink\") or rows[2]!=0 or rows[3]!=0 or rows[4]!={}: return false",plan.theme[0].value.0);
                println!("\tentries[0]=rows[4]\n\tentries[2]={}",css.len());
            }
        }
        println!("\treturn dst.as_slice().eq_at(0,b\"{}\")",crate::literal(&expected));
    }
    fs::remove_dir_all(root).unwrap();
}
