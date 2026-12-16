pub fn rounded(n:u64,step:u64)->u64 {round(n,step)}
pub fn rows() {
    let base="# Device rows\n\n[hello]\nbytes = 1\n\n[notes]\nbytes = 2\n\n[list]\nbytes = 3\n";
    let row="[notebook]\nbytes = 4";
    let revised=add_row(base,"notes","notebook",row).unwrap();
    for (s,after,app,next) in [(base,"notes","notebook",row),(base,"missing","notebook",row),(&revised,"notes","notebook",row),
        (&revised,"notes","notebook","[notebook]\nbytes = 5"),(base,"list","notebook",row),
        (base,"hello","list","[list]\nbytes=3"),(base,"hello","list","[list]\nother=3"),
        ("  [a]  \r\nx=1 \r\n\n[b]\ny=1","a","a","[a]\nx=4"),("bad","x","a","[a]"),
        ("[a]\nx=1","a","a","bad"),("[a]\nx=1","a","a","[a]\nx=1\ny=2"),
        ("[a]\nx=1\ny=2","a","a","[a]\ny=2\nx=1"),("[a]\nx=1","a","a","[a]\nx=4294967297")] {
        let result=add_row(s,after,app,next).map_err(String::from);
        let code=match &result {
            Err(e) if e.contains("ledger has no")=>3, Err(_)=>4,
            Ok(v) if v==s=>0, Ok(_) if s.contains(&format!("[{app}]"))=>1, Ok(_)=>2
        };
        println!("{}",json!(["row",s,after,app,next,code,result.unwrap_or_default()]));
    }
}
