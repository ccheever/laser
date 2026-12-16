fn candidates() {
    for (i, s) in [
        "",
        "lib/index",
        "é.js",
        ".jsx",
        "x.mjs",
        "a.cjs",
        "file.d.ts",
        "a.d.mts",
        ".d.cts",
        ".ts",
        "a.js.b",
        "a.JS",
    ]
    .iter()
    .enumerate()
    {
        let files = module_file_candidates(Path::new(s));
        println!("fn test_candidates{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,64]=fixed_new()\n  let base={}",literal(s.as_bytes()));
        for (j, f) in files.iter().enumerate() {
            let text = f.as_os_str().as_encoded_bytes();
            println!("  if ts_candidate(base:,directory:false,index:{j},edit dst:dst.as_mut_slice().take_mut({}))!={}: return false",text.len(),text.len());
            println!(
                "  if not dst.as_slice().eq_at(0,{}): return false",
                literal(text)
            );
        }
        println!("  return ts_candidate(base:,directory:false,index:{},edit dst:dst.as_mut_slice())== -1",files.len());
    }
    println!("fn test_index_order()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,20]=fixed_new()");
    let files = directory_index_candidates(Path::new(""));
    for (j, f) in files.iter().enumerate() {
        let text = f.as_os_str().as_encoded_bytes();
        println!("  if ts_candidate(base:b\"\",directory:true,index:{j},edit dst:dst.as_mut_slice().take_mut({}))!= -2: return false",text.len()-1);
        println!("  if ts_candidate(base:b\"\",directory:true,index:{j},edit dst:dst.as_mut_slice())!={}: return false",text.len());
        println!(
            "  if not dst.as_slice().eq_at(0,{}): return false",
            literal(text)
        );
    }
    println!("  return ts_candidate(base:b\"\",directory:true,index:{},edit dst:dst.as_mut_slice())== -1",files.len());
}
