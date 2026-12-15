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
