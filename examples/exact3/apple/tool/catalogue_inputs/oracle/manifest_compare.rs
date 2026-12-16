type Result<T> = std::result::Result<T,String>;
mod ci {include!(concat!(env!("W"),"/abi/catalogue.rs"));}
mod linked {use super::*; include!(concat!(env!("W"),"/manifest.rs"));}
mod stock {use super::*; include!(concat!(env!("W"),"/manifest_original.rs"));}
use std::fs;
fn root()->std::path::PathBuf { std::path::PathBuf::from(env!("RUST_TREE")) }
include!(concat!(env!("W"),"/manifest_fixture.rs"));
fn root_manifest_input(src:&[u8])->Result<String>{
    let want=stock::root_manifest_input(src);
    let got=linked::root_manifest_input(src);
    assert_eq!(got,want,"manifest bytes: {src:?}");
    got
}
fn verify(src:&[u8]){ let _=root_manifest_input(src); }
fn main(){
    root_manifest_input_excludes_only_workspace_member_lists();
    let root=std::fs::read(std::path::Path::new(env!("RUST_TREE")).join("Cargo.toml")).unwrap();
    verify(&root);
    let mut seed=0x328cf8a5u32;
    let mut buffer=String::new();
    use std::fmt::Write;
    for raw in [b"[workspace".as_slice(), b"members = [", b"a = 1\na = 2\n",b"\xff",b"workspace = 2",b"[workspace]\nmembers=['a']\n",b"default-members=[]\n"]{
        verify(raw);
    }
    let mut compared=0;
    for i in 0..1_000_000 {
        compared+=1;
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        buffer.clear();
        let eol=if seed&1==0 {"\r\n"} else {"\n"};
        let list=["members","exclude","default-members","other"][(seed>>10) as usize%4];
        match i%16 {
            0 => {verify(&[b'#',b' ',(seed>>16) as u8]);continue},
            1 => {verify(&[b'#',b' ',(seed>>8) as u8,0xe2,0x82]);continue},
            2 => write!(buffer,"[workspace]{eol}{list}=[]"),
            3 => write!(buffer,"[workspace]{eol}{list}=['a','b']{eol}resolver='{}'",seed%4),
            4 => write!(buffer,"[workspace.dependencies]{eol}dep={{ path='p{seed}' }}"),
            5 => write!(buffer,"[profile.release]{eol}opt-level={} # {seed}",seed%4),
            6 => write!(buffer,"workspace.{list}=['{seed}']"),
            7 => write!(buffer,"[package]{eol}name='lib{seed}'{eol}version='0.1.0'"),
            8 => write!(buffer,"workspace={{ {list}=['x'], resolver='3' }}"),
            9 => write!(buffer,"[workspace]{eol}{list}=['a']{eol}[workspace.package]{eol}edition='2024'"),
            10 => write!(buffer,"[[bin]]{eol}name='α{seed}'{eol}[[bin]]{eol}name='β'"),
            11 => write!(buffer,"[profile.dev]{eol}debug-assertions={}",seed&64!=0),
            12 => write!(buffer,"[workspace]{eol}resolver='2'{eol}{list}=[{eol}'{seed}',{eol}]"),
            13 => write!(buffer,"# {seed}{eol}[workspace]{eol}members=[]"),
            14 => write!(buffer,"[package.metadata]{eol}nested=[[1,2],[],[{}]]",seed%300),
            _ => write!(buffer,"[workspace]{eol}members=['x']{eol}exclude=[]{eol}default-members=['x']{eol}resolver='2'"),
        }.unwrap();
        verify(buffer.as_bytes())
    }
    println!("{compared}");
}
