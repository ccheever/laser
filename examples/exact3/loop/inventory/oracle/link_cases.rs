use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

@ADAPTER@

fn reference(root: &Path, name: &str, result: std::io::Result<PathBuf>) -> Result<String, String> {
@REFERENCE@
}

pub fn run(n: usize) {
    let mut random=0xf08bc23du32;
    let mut good=0;
    let mut bad=0;
    for i in 0..n {
        random=random.wrapping_mul(1664525).wrapping_add(1013904223);
        let dir=format!("a{random}");
        let mut clean=format!("/{dir}").into_bytes();
        if i%7==0 {clean.push(0xff);}
        let mut root=clean.clone();
        let mut target=clean;
        match (random>>12)%12 {
            0=>root.clear(),
            1=>root.extend_from_slice(b"/./"),
            2=>root.extend_from_slice(b"///"),
            3=>root.extend_from_slice(b"/.."),
            4=>root=vec![b'/'],
            5=>root=vec![b'.'],
            6=>root.extend_from_slice(b"/sub"),
            7=>root.extend_from_slice(b"/./sub/."),
            8=>root.extend_from_slice(b"/.a"),
            9=>root.extend_from_slice(b"/.//sub////"),
            _=>(),
        }
        match (random>>24)%8 {
            0=>(),
            1=>target.push(b'x'),
            2=>target.extend_from_slice(b"/sub"),
            3=>target.extend_from_slice(b"/sub/\xff"),
            4=>target.extend_from_slice(b"/.a/file"),
            5=>target.extend_from_slice(b"/sub/\xe2\x82\xac/file"),
            6=>target.extend_from_slice(b"/\xff"),
            _=>target.extend_from_slice(b"/sub/dir/file"),
        }
        let root=Path::new(OsStr::from_bytes(&root));
        let path=Path::new(OsStr::from_bytes(&target));
        let name=format!("path/{i}");
        let host=||if i%17==0 {Err(std::io::Error::other("denied"))} else {Ok(path.to_owned())};
        let expected=reference(root,&name,host());
        let reply=project_link(root,&name,host());
        assert_eq!(reply,expected,"trial {i} root {root:?} target {target:?}");
        if reply.is_ok(){good+=1}else{bad+=1}
    }
    println!("links={good} errors={bad}");
}
