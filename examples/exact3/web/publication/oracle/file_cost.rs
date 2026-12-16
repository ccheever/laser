use publication_map::Files;
use std::{collections::BTreeSet, hint::black_box, time::Instant};
mod publication { include!(env!("BINDINGS")); }

fn collect(rows: &[(String,Vec<u8>)], k: bool) -> (Files,BTreeSet<String>) {
    if k {
        let mut pages=Vec::new();
        for (key,value) in rows {
            publication_files::frame(&mut pages,key,value);
        }
        publication_files::collect(&Files::new(),None,&[],&pages,false,false)
    } else {
        let mut files=Files::new();
        let mut names=BTreeSet::new();
        for (key,value) in rows {
            names.insert(key.clone());
            files.insert(key.clone(),value.clone());
        }
        (files,names)
    }
}

fn main() {
    let args:Vec<_>=std::env::args().collect();
    let n:usize=args[1].parse().unwrap();
    let reverse=args[2]=="reverse";
    let k=args[3]=="k";
    let mut rows:Vec<_>=(0..n).map(|i|(format!("page-{i:08}.html"),vec![i as u8;256])).collect();
    if reverse { rows.reverse(); }
    let start=Instant::now();
    let (files,names)=black_box(collect(black_box(&rows),k));
    let elapsed=start.elapsed().as_nanos();
    assert_eq!(files.len(),n);
    assert_eq!(names.len(),n);
    for (name,bytes) in &rows {
        assert_eq!(files.get(name),Some(bytes));
        assert!(names.contains(name));
    }
    std::fs::write(&args[4],elapsed.to_string()).unwrap();
}
