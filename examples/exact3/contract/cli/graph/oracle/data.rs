use std::path::{Path, PathBuf};
use std::fs;
include!("ts_file.in");

fn main() {
    let dir = Path::new("candidates");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    fs::create_dir_all(dir).unwrap();
    let mut seed=702u32;
    for name in ["app","app.js","app.mjs","lib.tsx","λ.js"] {
        let stem = dir.join(name);
        let choices=["",".ts",".tsx",".mts",".js",".mjs","/index.ts","/index.js"];
        let mut candidates=choices.iter().map(|ext|dir.join(format!("{name}{ext}"))).collect::<Vec<_>>();
        if name.ends_with(".js") || name.ends_with(".mjs") {
            candidates.push(stem.with_extension("ts"));
            candidates.push(stem.with_extension("tsx"));
        }
        for i in 0..32 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut present = match i {
                0=>0, 1..=10=>1<<(i-1), _=>seed>>22,
            } & ((1<<candidates.len())-1);
            if present&1!=0 {present &= !192}
            if stem.is_dir(){fs::remove_dir_all(&stem).unwrap()}
            for (n,path) in candidates.iter().enumerate() {
                if path.is_file() {fs::remove_file(path).unwrap()}
                if present&(1<<n)!=0 {
                    fs::create_dir_all(path.parent().unwrap()).unwrap();
                    fs::write(path,"").unwrap();
                }
            }
            let chosen = ts_file(&stem);
            println!("{name}\t{present}\t{}",chosen.as_ref().map(|p|p.strip_prefix(dir).unwrap().to_str().unwrap()).unwrap_or("-"));
        }
        for path in candidates {if path.is_file() {fs::remove_file(path).unwrap()}}
        if stem.is_dir(){fs::remove_dir_all(&stem).unwrap()}
    }
}
