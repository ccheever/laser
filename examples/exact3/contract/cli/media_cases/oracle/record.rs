fn save(kind:u32,rel:&str,text:&str,d:usize,c:usize,n:usize) {
    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open("guard.bin").unwrap();
    for x in [kind,rel.len() as u32,text.len() as u32,d as u32,c as u32,n as u32] {
        f.write_all(&x.to_le_bytes()).unwrap();
    }
    f.write_all(rel.as_bytes()).unwrap();
    f.write_all(text.as_bytes()).unwrap();
}
fn rust_escapes(rel:&str,text:&str)->((usize,usize),Vec<String>){
    let r=original_escapes(rel,text);
    save(0,rel,text,r.0.0,r.0.1,r.1.len());
    r
}
fn readers(rel:&str,text:&str)->(Vec<String>,Vec<usize>){
    let r=original_readers(rel,text);
    save(1,rel,text,0,0,r.0.len());
    r
}
fn files(root:&Path,dir:&str,out:&mut Vec<PathBuf>){
    let start=out.len();
    original_files(root,dir,out);
    for p in &out[start..] {
        save(2,&p.strip_prefix(root).unwrap().to_string_lossy(),"",0,0,1);
    }
}
