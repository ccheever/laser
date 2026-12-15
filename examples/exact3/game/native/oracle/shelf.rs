fn hex(b:&[u8])->String{
    if b.is_empty(){return "-".into()}
    b.iter().map(|x|format!("{x:02x}")).collect()
}
fn main(){
    let root=std::env::temp_dir().join("paths");
    std::fs::create_dir(&root).unwrap();
    for digest in [0u64,1,u64::MAX,0x11008abcdea122ff]{
        let path=format!("records/{digest:016x}");
        println!("record {digest} {}",hex(path.as_bytes()));
        for n in [0usize,1,19,256]{
            let facts=vec![128;n];
            let args=vec![17;n%13];
            let mut c=Writer::new();
            c.u32(1);
            c.u64(digest);
            c.bytes(&facts);
            c.raw(&args);
            println!("origin {digest} {} {} {}",hex(&facts),hex(&args),hex(c.as_bytes()));
        }
        for paths in ["","small\n", "0123456789abcdef x","0000000000000001 \n0000000000000001 z\r\n",
            "ffffffffffffffff a.png\r\n0000000000000000 日本.png\nffffffffffffffff other"]{
            std::fs::write(root.join("catalogue.paths"),paths).unwrap();
            let e=format!("bad {digest:016x}");
            let result=named(&root,e.clone());
            let file=result.strip_prefix(&format!("{e} (assets/")).and_then(|s|s.strip_suffix(')')).unwrap_or("");
            println!("asset {} {} {}",hex(paths.as_bytes()),hex(e.as_bytes()),hex(file.as_bytes()));
        }
    }
    for a in [0,1,2,127,128,254,255]{
        let mut row=vec![0,10,255,a, 9,255,129,a, 32,255];
        print!("premul {} ",hex(&row));
        transform(&mut row);
        println!("{}",hex(&row));
    }
}
