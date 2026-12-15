use std::{ffi::OsStr,path::{Path,PathBuf},process::Command};
pub use crate::fixture_support::{isolate_cargo,link_registry};

fn text(key:u32)->String {
    let mut b=[0;64];
    let n=crate::fixture_k::ffi::lo_process_fixture_text(key,&mut b).unwrap();
    String::from_utf8(b[..n as usize].to_vec()).unwrap()
}

pub fn cargo_home(root:&Path)->PathBuf {root.join(text(0))}

pub fn prepare(cmd:&mut Command)->usize {
    let declared:Vec<_>=cmd.get_envs().map(|(k,v)|(k.to_owned(),v.map(OsStr::to_owned))).collect();
    let mut depth=0;
    let home=cmd.get_current_dir().into_iter().flat_map(Path::ancestors).find_map(|dir|{
        depth+=1;
        let path=cargo_home(dir);
        path.is_dir().then_some(path)
    });
    let rustup=home.as_ref().map(|h|h.join("rustup")).filter(|p|p.is_dir());
    let pin=option_env!("RUSTUP_TOOLCHAIN");
    let inherited:Vec<_>=(1..=6).map(|i|std::env::var_os(text(i))).collect();
    let mask=inherited.iter().enumerate().fold(0,|m,(i,v)|m|((v.is_some() as u32)<<i));
    let mut plan=[0;14];
    let visits=crate::fixture_k::ffi::lo_process_fixture(declared.len().try_into().unwrap(),depth,mask,
        home.is_some(),rustup.is_some(),pin.is_some(),&mut plan).unwrap();
    cmd.env_clear();
    for id in plan {
        let key=text(id.into());
        match id {
            0=>break,
            1..=6=>cmd.env(key,inherited[id as usize-1].as_ref().unwrap()),
            7=>cmd.env(key,home.as_ref().unwrap()),
            9=>cmd.env(key,rustup.as_ref().unwrap()),
            14=>cmd.env(key,pin.unwrap()),
            _=>{let (k,v)=key.split_once('=').unwrap();cmd.env(k,v)}
        };
    }
    for (k,v) in declared {
        match v {Some(v)=>cmd.env(k,v),None=>cmd.env_remove(k)};
    }
    visits as usize
}

pub fn command(program:impl AsRef<OsStr>)->Command {
    let mut cmd=Command::new(program);
    prepare(&mut cmd);
    cmd
}

pub fn command_in(program:impl AsRef<OsStr>,dir:&Path)->Command {
    let mut cmd=Command::new(program);
    cmd.current_dir(dir);
    prepare(&mut cmd);
    cmd
}
