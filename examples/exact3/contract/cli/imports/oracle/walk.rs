use std::io;
use std::path::Path;
use contract_syntax::scope::STATUS_CALLS;
use contract_syntax::UseDecl;
#[path = "abi/imports.rs"]
mod cli_k;

// Record the exact ordered directory operations. The distinction between
// descending into a child and reading it is visible even on failure.
struct Directory<'a>(&'a mut Vec<(char, String)>);
impl<'a> Directory<'a> {
    fn child(self, name: &str, create: bool) -> io::Result<Self> {
        assert!(!create);
        self.0.push(('C',name.into()));
        Ok(self)
    }
    fn read(self, name: &str) -> io::Result<Vec<u8>> {
        self.0.push(('R',name.into()));
        Ok(name.as_bytes().to_vec())
    }
}

mod exact_filesystem {
    pub fn refuse(message: &'static str)->std::io::Error {
        std::io::Error::other(message)
    }
}
mod original {
    use super::*;
    include!("fragments.rs");
}
include!("entry.rs");

fn compare(path:&[u8]) {
    use std::os::unix::ffi::OsStrExt;
    let path=Path::new(std::ffi::OsStr::from_bytes(path));
    let (mut expected,mut actual)=(vec![],vec![]);
    let a=original::read_relative(Directory(&mut expected),path).map_err(|e|e.to_string());
    let b=read_relative(Directory(&mut actual),path).map_err(|e|e.to_string());
    assert_eq!((a,expected),(b,actual),"{path:?}");
}

fn main(){
    let mut n=0;
    for name in STATUS_CALLS.iter().copied().chain(["t","path","formatId","","pending_","now","sum","replace","X","α"]) {
        let stdlib=exact_plan::Stdlib::from_name(name).is_some();
        let expected=original::compiler_call(name);
        assert_eq!(cli_k::cli_compiler_call(name.as_bytes(),stdlib).unwrap(),expected);
        println!("call\t{name}\t{stdlib}\t{expected}");
    }
    for source in include_str!("uses.txt").lines(){
        let file=contract_syntax::parse(&format!("{source}\ncomponent App\n  view\n    text \"x\"\n")).unwrap();
        let decl=&file.uses[0];
        let mut names=vec![];
        let mut ends=vec![];
        for name in &decl.names {
            names.extend_from_slice(name.name.as_bytes());
            ends.push(names.len() as u32);
        }
        let expected=original::described(decl);
        let mut dst=vec![0;expected.len()];
        let size=cli_k::cli_described(decl.path.as_bytes(),&names,&ends,&mut dst).unwrap();
        assert_eq!(size,expected.len() as i64);
        assert_eq!(dst,expected.as_bytes());
        println!("describe\t{}\t{}\t{ends:?}\t{expected}",decl.path,std::str::from_utf8(&names).unwrap());
    }
    for i in 0..=255{
        compare(&[b'a',b'/',i,b'/',b'b']);
        n+=1;
    }
    let parts:&[&[u8]]=&[b"",b".",b"..",b"./",b"../",b"///",b"/",b"\\",b"/.//",b"foo",b"bar",
        b"x.contract",b"\xff",b"\x00",b"/..",b".x","α".as_bytes(),b"\xc0\x80",b"\xe2\x80"];
    let mut seed=213u64;
    let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32)as usize};
    let mut path=vec![];
    for _ in 0..1_000_000 {
        path.clear();
        for _ in 0..next()%12 {
            path.extend_from_slice(parts[next()%parts.len()]);
        }
        compare(&path);
        n+=1;
    }
    println!("paths\t{n}");
}
