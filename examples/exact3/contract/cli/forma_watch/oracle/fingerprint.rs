mod fw { include!("abi/watch.rs"); include!("pool.rs"); }
mod walk {
    pub fn fact_line(kind:u32,p:&std::path::Path,value:&str)->String {
        let path=p.to_string_lossy();
        let mut dst=vec![0;path.len()+value.len()+11];
        let n=super::fw::cli_walk_facts(kind,path.as_bytes(),value.as_bytes(),&mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        String::from_utf8(dst).unwrap()
    }
}
mod k {
    use crate::fw;
    use std::path::{Path,PathBuf};
    include!("fingerprint_adapter.rs");
}
mod oracle {
    use std::path::{Path,PathBuf};
    include!("fingerprint_body.rs");
}
fn main(){
    use std::fs;
    use std::path::Path;
    let root=Path::new("fs-cases");
    if root.exists() {fs::remove_dir_all(root).unwrap();}
    let pkg=root.join("node_modules/@scope/example");
    fs::create_dir_all(pkg.join("more")).unwrap();
    let mut inputs=vec![root.join("app.contract")];
    let mut count=0;
    let mut compare=|inputs:&[_]|{
        let digests=vec!["digest".to_string();inputs.len()];
        let expected=oracle::fingerprint_read(root,inputs,&digests,"facts\n");
        assert_eq!(k::fingerprint_read(root,inputs,&digests,"facts\n"),expected);
        count+=1;
    };
    compare(&inputs);
    fs::write(root.join("app.contract"),"view").unwrap();
    for name in ["target",".exact",".git","strings","a\nb","targeted",".exact2"] {
        fs::create_dir(root.join(name)).unwrap();
        fs::write(root.join(name).join("x"),"x").unwrap();
        compare(&inputs);
    }
    fs::write(pkg.join("package.json"),"{}").unwrap();
    inputs.extend([pkg.join("index.contract"),pkg.join("more/icon.svg")]);
    compare(&inputs);
    #[cfg(unix)] {
        for (to,name) in [("strings","link"),(".","loop"),("app.contract","file"),("missing","broken")]{
            std::os::unix::fs::symlink(to,root.join(name)).unwrap();
            compare(&inputs);
        }
    }
    fs::remove_dir_all(root).unwrap();
    println!("{count} filesystem snapshots");
    let mut seed=187u64;
    let mut dst=[0;128];
    let mut compared=0;
    for i in 0..1_000_000 {
        compared+=1;
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let seconds=if i%7==0{0}else{seed.rotate_left(13)};
        let fraction=(seed%1_000_000_000)as u32;
        let size=seed;
        let stamp=format!("{}\t{}",size,seconds as u128*1_000_000_000+fraction as u128);
        let expected=match i%5 {
            0=>format!("file\tp\t{stamp}"),
            1=>"dir\tp".into(),
            4=>"link\tp\tt\t".into(),
            _=>format!("link\tp\tt\t{stamp}"),
        };
        let n=fw::cli_fw_entry(i%5,b"p",b"t",size,seconds,fraction,&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],expected.as_bytes(),"{i}");
    }
    println!("{compared} stamps");
}
