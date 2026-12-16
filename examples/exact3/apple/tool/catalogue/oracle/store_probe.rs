#![allow(dead_code, unused_imports)]
use exact_apple_tool::Result;
use std::{fs, path::{Path, PathBuf}};

fn main() {
    use store::*;
    let a="a".repeat(64);
    let b="b".repeat(64);
    println!("machine {:?}",Store::machine().map(|s| s.root==Path::new(&std::env::var_os("EXACT_APPLE_CATALOGUE_CACHE").unwrap())));
    println!("entry {} {}",matches_entry(&a),matches_entry("guest"));
    let cache=Path::new("cache");
    let source=Path::new("source");
    let destination=Path::new("destination");
    let bytes=vec![90;131073];
    fs::write(source,&bytes).unwrap();
    let owner=Store::new(cache.to_owned(),bytes.len() as u64);
    {
        let p=owner.publication(&a);
        println!("refusal {:?}",p.restore(&a,destination,||Err("build refused".into())));
        println!("miss {:?}",p.restore(&a,destination,||Ok(source.to_owned())));
        println!("first {:?}",p.commit(&a,destination));
        println!("again {:?}",p.commit(&a,destination));
        println!("hit {:?}",p.restore(&a,Path::new("hit"),||Err("unexpected build".into())));
        println!("missing {:?}",p.commit(&a,Path::new("no-file")));
        println!("failed copy {:?}",build_into(Path::new("no-dir/out"),||Ok(source.to_owned())));
        println!("failed rename {:?}",activate_catalogue(Path::new("absent"),Path::new("active")));
    }
    {
        let p=owner.publication(&b);
        println!("evict {:?}",p.commit(&b,source));
        println!("inventory {} {}",cache.join(&a).exists(),cache.join(&b).exists());
        fs::write(source,b"replacement").unwrap();
        println!("different {:?}",p.commit(&b,source));
        println!("removed {}",!cache.join(&b).exists());
        println!("rebuild {:?}",p.commit(&b,source));
        let dir=cache.join(&b);
        if dir.exists() {fs::write(dir.join("sha256"),b"malformed").unwrap();}
        println!("corrupt {:?}",p.restore(&b,Path::new("repair"),||Ok(source.to_owned())));
    }
    owner.disable("reason one");
    owner.disable("reason two");
    let p=owner.publication(&a);
    println!("disabled {:?}",p.restore(&a,Path::new("local"),||Ok(source.to_owned())));
    println!("ignored {:?}",p.commit(&a,source));
    let broken=Store::new(source.to_owned(),256);
    println!("unavailable {:?}",broken.publication(&b).restore(&b,Path::new("uncached"),||Ok(source.to_owned())));
    // Exercise non-UTF-8 OS bytes even where the filesystem rejects that name.
    use std::os::unix::ffi::OsStrExt;
    for raw in [&b"key"[..],&[0xff]] {
        println!("key {:?}",record(Path::new(std::ffi::OsStr::from_bytes(raw)),"abc"));
    }
    let small=Store::new("small".into(),0);
    println!("oversize {:?}",small.publication(&b).commit(&b,source));
}
