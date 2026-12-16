#[test]
fn harvest_extra() {
    use serde_json::json;
    let dir=PathBuf::from(std::env::var_os("CHECKS_VECTOR_DIR").unwrap());
    let mut rows=Vec::new();
    let patterns=Patterns::load(None).unwrap();
    for ext in "rs js mjs cjs jsx ts tsx py sh bash zsh c h cc cpp hpp m mm swift kt java go lean css html wgsl glsl contract ex sql rb txt md toml json jsonl yaml yml xml svg csv lock wav der heic heif png jpg jpeg gif webp ico avif ttf otf woff woff2 wasm pdf zip gz mp3 mp4 JPEG TXT unknown".split_whitespace() {
        let path=format!("leaf/a.{ext}");
        let raw=b"\0";
        let item=inputs::Input::fixture(&path,Ok(raw.to_vec()));
        let report=inspect_file(&path,&item,&patterns,&Table::default()).unwrap();
        let flags=report.source_files+2*usize::from(is_binary(&path))+4*usize::from(is_text(&path))+16*usize::from(report.by_category.contains_key("unrecognized-nul"));
        rows.push(json!(["file",path,"\0",flags]));
    }
    for name in ["leaf/long.rs","vendor/x.png","LICENSE","a/NOTICE.md","AUTHORS","x/COPYING-2",".rs"] {
        for (prefix,n) in [("",1500),("",1501),("#!",1501)] {
            let text=format!("{prefix}{}","\n".repeat(n));
            let item=inputs::Input::fixture(name,Ok(text.as_bytes().to_vec()));
            let report=inspect_file(name,&item,&patterns,&Table::default()).unwrap();
            let flags=report.source_files+2*usize::from(is_binary(name))+4*usize::from(is_text(name))+8*usize::from(report.by_category.contains_key("source-cap"));
            rows.push(json!(["limit",name,prefix,n,flags]));
        }
    }
    for domain in ["","foo.example.com.","EXAMPLE.ORG","a.example.net..","example.Net","foo.TEST","dev.invalid","sample.localhost","a.example","mytest","test.net","foo.org"] {
        rows.push(json!(["reserved",domain,reserved(domain)]));
    }
    for path in ["","/","..","./","./a","./.","a/./","a/../","a/b/c","a//b/","...","a.","X/../b","é/📦"] {
        rows.push(json!(["path",path,validate_path(path).is_ok()]));
    }
    for (file,dir) in [("a/b","a"),("ab","a"),("a","a"),("x",""),("x","."),("a/","a/")] {
        rows.push(json!(["under",file,dir,under(file,dir)]));
    }
    for (a,b) in [("",""),("fixture","absent"),("a","bc"),("ab","c"),("🙂","目录")] {
        rows.push(json!(["scope",a,b,inputs::digest([a.as_bytes(),b.as_bytes()])]));
    }
    for names in [vec![],vec!["b"],vec!["c","b","a"]] {
        let map: Inputs=names.iter().map(|name| (name.to_string(),inputs::Input::fixture(name,Ok(name.as_bytes().to_vec())))).collect();
        let key=inputs::content_key(&map,&map.keys().cloned().collect(),"id");
        rows.push(json!(["key","id",map.iter().map(|(k,v)| (k,&v.fingerprint)).collect::<Vec<_>>(),key]));
    }
    let owners=crate::owners::Owners::parse("[[owner]]\npath='src'\nowner='one'\n[[owner]]\npath='lib/x'\nowner='two'").unwrap();
    for file in ["src","src/a","src2/b","lib","lib/x/a","lib/xy","💡/a","", "/"] {
        let n=if owners.row(file).is_err(){file.split('/').next().unwrap().len()}else{u32::MAX as usize};
        rows.push(json!(["owner",file,n]));
    }
    let mut map=std::collections::BTreeMap::new();
    for key in ["z","z","a","b","é","a/","A","", "ab","a","x","aa","123","x","😄","e\u{301}"] {
        let next=map.len();
        let slot=*map.entry(key).or_insert(next);
        let entries=map.iter().map(|(key,n)| (*key,*n)).collect::<Vec<_>>();
        rows.push(json!(["index",key,slot,entries]));
    }
    // PRIVACY_ROWS
    declared::harvest_paths(&mut rows);
    format::harvest_hunks(&mut rows);
    file_cache::harvest_names(&mut rows);
    fs::write(dir.join("extra.jsonl"),rows.into_iter().map(|v|v.to_string()+"\n").collect::<String>()).unwrap();
}
