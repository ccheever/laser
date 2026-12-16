use std::{fs,hint::black_box,path::Path,time::Instant};
#[allow(dead_code)]
#[path="abi/walk.rs"]
mod walk_abi;
#[path="adapter/walk.rs"]
mod transport;
// REFERENCE

fn main(){
    let root=Path::new("bench-walk");
    if root.exists(){fs::remove_dir_all(root).unwrap()}
    for dir in ["lib","lib/detail","target","node_modules","dist",".hidden"]{
        let path=root.join(dir);
        fs::create_dir_all(&path).unwrap();
        for name in ["model.rs","main.js","view.contract","other.txt"]{
            fs::write(path.join(name),b"x".repeat(128)).unwrap();
        }
    }
    let expected=app_text(root);
    assert_eq!(expected,transport::app_text(root));
    assert_eq!(expected.len(),6*129);
    let arms:[fn(&Path)->String;3]=[app_text,app_text,transport::app_text];
    for r in 0..18 {
        let mut ns=[0;3];
        for j in 0..3 {
            let i=(j+r)%3;
            let f=black_box(arms[i]);
            let start=Instant::now();
            for _ in 0..64 {black_box(f(black_box(root)));}
            ns[i]=start.elapsed().as_nanos();
        }
        if r>=3 {println!("{} {} {}",ns[0],ns[1],ns[2]);}
    }
    fs::remove_dir_all(root).unwrap();
}
