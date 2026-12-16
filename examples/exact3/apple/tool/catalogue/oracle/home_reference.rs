//! Observe the pinned ancestor search and frozen Cargo home filesystem requests.
use std::{cell::RefCell,path::{Path,PathBuf},ffi::OsString,io,os::unix::ffi::{OsStrExt,OsStringExt},os::unix::fs::PermissionsExt};
type Result<T>=std::result::Result<T,String>;
fn hex(bytes:&[u8])->String {bytes.iter().map(|b|format!("{b:02x}")).collect()}
fn path(p:&Path)->String {hex(p.as_os_str().as_bytes())}
fn arg(i:usize)->PathBuf {std::env::args_os().nth(i).unwrap().into()}
fn mode()->String {std::env::args_os().nth(1).unwrap().into_string().unwrap()}
fn op(label:&str,p:&Path)->io::Result<()> {
    println!("{label} {}",path(p));
    if mode()==label {Err(io::Error::other("failure"))} else {Ok(())}
}
mod fs {
    use super::*;
    pub fn canonicalize(p:&Path)->io::Result<PathBuf> {
        let resolved=match p.as_os_str().as_bytes() {
            b"/ws"=>Some("/real/src/inner"), b"/alias"|b"/real/.cargo"=>Some("/home"),
            b"/x/.cargo"=>Some("/live/.cargo"),_=>None
        };
        let value=resolved.map(PathBuf::from).unwrap_or_else(||p.into());
        println!("canonical {} {}",path(p),path(&value));
        if resolved.is_some(){Ok(value)}else{Err(io::Error::other("missing"))}
    }
    pub fn create_dir_all(p:&Path)->io::Result<()> {
        op(if p.ends_with(".exact-cargo-home"){"frozen"}else{"root"},p)
    }
    pub fn write(p:&Path,bytes:&[u8])->io::Result<()> {
        println!("bytes {}",hex(bytes));
        op("write",p)
    }
    pub fn set_permissions(p:&Path,perm:std::fs::Permissions)->io::Result<()> {
        println!("mode {}",perm.mode());
        op("protect",p)
    }
    pub struct Entry(PathBuf);
    impl Entry {
        pub fn path(&self)->PathBuf {self.0.clone()}
        pub fn file_name(&self)->OsString {println!("entry {}",path(&self.0));self.0.file_name().unwrap().into()}
    }
    pub fn read_dir(p:&Path)->io::Result<std::vec::IntoIter<io::Result<Entry>>> {
        let parent=p!=arg(2);
        op(if parent {"parent"}else{"source"},p)?;
        let names:&[&[u8]]=if parent {
            &[b"work",b".exact-cargo-home",b"vendor",b"existing",b"config"]
        }else{
            &[b"config.toml",b"config",b"registry",b"existing",b".exact-cargo-home",b".package-cache",b"config.",b"Config",b"\xff"]
        };
        let mut rows=vec![Err(io::Error::other("ignored"))];
        if mode()!="empty" {
            for name in names {rows.push(Ok(Entry(p.join(OsString::from_vec(name.to_vec())))));}
        }
        Ok(rows.into_iter())
    }
}
fn metadata(link:&Path)->io::Result<()> {
    let exists=link.ends_with("existing")||link.ends_with(".package-cache-mutate")||
        (link.ends_with(".package-cache")&&mode()=="shared");
    println!("metadata {} {}",path(link),u8::from(exists));
    if exists{Ok(())}else{Err(io::Error::other("absent"))}
}
fn symlink(p:impl AsRef<Path>,link:&Path)->io::Result<()> {
    println!("link {} {}",path(p.as_ref()),path(link));
    Err(io::Error::other("ignored"))
}
fn directory(p:&Path)->bool {
    println!("directory {}",path(p));
    mode()!="missing"
}
struct ReadFiles {
    cargo_home:Option<PathBuf>,ancestor_cargo_home:Option<PathBuf>,
    cargo_home_configs:RefCell<Vec<(String,Vec<u8>)>>
}
impl ReadFiles {
    fn watch(&self,p:&Path)->io::Result<()> {op("watch",p)}
}
mod pinned {
    use super::*;
    include!("home_original.rs");
    pub fn find(a:&Path,b:&Path)->Option<PathBuf> {ancestor_cargo_dir(a,b)}
}
fn main() {
    let m=mode();
    let home=arg(2);
    let work=arg(3);
    let result=if m=="ancestor" {Ok(pinned::find(&work,&home))}
    else {
        let configs=vec![("config".into(),b"first".to_vec()),("config.toml".into(),vec![]),("config".into(),vec![0,255])];
        let read=ReadFiles{cargo_home:(m!="none").then_some(home),
            ancestor_cargo_home:(m=="pinned").then(||PathBuf::from("/watched")),
            cargo_home_configs:RefCell::new(configs.into_iter().take(std::env::args_os().nth(4).unwrap().to_str().unwrap().parse().unwrap()).collect())};
        read.freeze_cargo_home(&work)
    };
    match result {
        Ok(Some(p))=>println!("ok {}",path(&p)),Ok(None)=>println!("none"),Err(e)=>println!("error {e}"),
    }
}
