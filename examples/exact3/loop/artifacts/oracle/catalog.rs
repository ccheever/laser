// The loop below uses the original Rust expressions on both sides of
// the external Git / Cargo calls, with deterministic resolution replies.
use super::*;
use std::collections::BTreeSet;
use std::io::Write;

pub(super) fn check(units:&mut [crate::units::Unit],seed:u32,save:bool){
    let commands=["true".to_string(),"cargo test".into(),format!("cargo test --manifest-path z{seed}/Cargo.toml"),
        "cargo build --manifest-path x/Cargo.toml".into(),"cargo test --manifest-path a/Cargo.toml".into(),
        "cargo test --manifest-path a/Cargo.toml -Fno".into(),"cargo build".into(),"cargo test --doc".into()];
    for (j,u) in units.iter_mut().enumerate(){
        let bits=(seed as usize)>>(7*j);
        u.check=commands[bits%8].clone();
        let cmd=Some(commands[(bits>>3)%8].clone());
        u.prepare=if bits&64!=0 {cmd.clone()} else {None};
        u.build_prepare=if bits&256!=0 {cmd.clone()}else{None};
        u.tool_build=if bits&128!=0 {Some("cargo build --manifest-path tool/Cargo.toml".into())}else{None};
        u.builds=if bits&1024!=0 {Some("reason".into())}else{None};
        u.exclusive.clear();
        if bits&512!=0 {u.exclusive.push("reserved".into())}
        u.workspaces=Workspaces::default();
    }
// CANDIDATES
    let mut projects=BTreeMap::new();
    let mut roots=vec![u64::MAX,0];
    let mut paths=String::new();
    for (i,&name) in names.iter().enumerate() {
        let value=match (seed>>(i+12))%4 {0=>None,1=>Some(""),2=>Some("a"),_=>Some("second")};
        projects.insert(name,value.map(PathBuf::from));
        roots.push(value.map_or(u64::MAX,|s|{
            let at=paths.len();
            paths.push_str(s);
            ((at as u64)<<32)|s.len() as u64
        }));
    }
// RESOLUTION
    let mut text=String::new();
    let mut span=|s:&str|{
        let at=text.len(); text.push_str(s); ((at as u64)<<32)|s.len() as u64
    };
    let mut catalog=vec![6+28*units.len() as u64,units.len() as u64,0,0,1,0];
    for u in units.iter(){
        let mut r=[0;28];
        for i in [1,3,4,5,6,7,8,9,10,11,16]{r[i]=u64::MAX}
        r[2]=span(&u.check);
        r[3]=u.prepare.as_deref().map_or(u64::MAX,&mut span);
        r[4]=u.build_prepare.as_deref().map_or(u64::MAX,&mut span);
        r[5]=u.tool_build.as_deref().map_or(u64::MAX,&mut span);
        r[7]=u.builds.as_deref().map_or(u64::MAX,&mut span);
        r[12]=u.exclusive.len() as u64;
        r[27]=u32::MAX as u64;
        catalog.extend(r);
    }
    catalog.push(0);
    let mut values=[0;6];
    let mut dst=[0;1024];
    let mut table=[0;9];
    let n=lo_artifacts_candidates(text.as_bytes(),&catalog,&mut [0;1024],&mut [0;512],&mut dst,&mut values,&mut table).unwrap();
    assert_eq!(n as usize,names.len(),"catalog {text:?}");
    for (i,&name) in names.iter().enumerate(){
        let t=values[i];
        assert_eq!(&dst[(t>>32) as usize..][..t as u32 as usize],name.as_bytes(),"{text:?}");
    }
    assert!(lo_artifacts_assign(paths.as_bytes(),&roots,&mut table).unwrap());
    let get=|i:u32|if i==u32::MAX {None} else {
        let t=roots[i as usize];
        Some(Path::new(&paths[(t>>32) as usize..][..t as u32 as usize]))
    };
    for (u,row) in units.iter().zip(table.chunks_exact(3)) {
        assert_eq!(row[2]&1!=0,u.workspaces.mismatched,"{text:?}");
        assert_eq!(get(row[0]),u.workspaces.check.as_deref(),"{text:?}");
        assert_eq!(get(row[1]),u.workspaces.shell_prepare.as_deref(),"{text:?}");
    }
    if save {
        let path=PathBuf::from(std::env::var_os("ART_DIR").unwrap()).join("catalog.jsonl");
        let mut f=std::fs::OpenOptions::new().append(true).open(path).unwrap();
        let format=|items:&[u64]|items.iter().map(u64::to_string).collect::<Vec<_>>();
        let expected=units.iter().map(|u|(&u.workspaces.check,&u.workspaces.shell_prepare,u.workspaces.mismatched)).collect::<Vec<_>>();
        writeln!(f,"{}",serde_json::json!([text,format(&catalog),names,paths,format(&roots),expected])).unwrap();
    }
}
