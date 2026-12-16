//! Generated comparisons use the original audit functions and the release ABI.
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::{Path, PathBuf}};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "abi/catalogue.rs"]
mod k;
include!("environment_reference.rs");

mod audit {
    use super::*;
    include!("audit_reference.rs");

    pub(super) fn record(file: &Path) -> Result<PathBuf> { dependency_record(file) }
    pub(super) fn sources(data: &str) -> Result<Vec<PathBuf>> {
        Ok(dependencies(data)?.collect())
    }
}
struct Random(u64);

impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a, T: Copy>(&mut self, choices: &'a [T]) -> T {
        choices[self.next() % choices.len()]
    }
    fn path(&mut self, raw: &mut Vec<u8>, index: usize) {
        raw.clear();
        let parts: &[&[u8]] = &[b"",b".",b"..",b"...",b"lib",b"libabc",b"\xff",b"out",
            b"a-b",b"deps",b"build-script-build",b"libx.a",b"libx..rlib",b"lib.rs",
            b"../out",b"/",b".d",b".hidden",b"p-q-",b"z.a",b" \t",b"\x80.o",b"//."];
        for j in 0..self.next()%10 {
            if j != 0 || self.next()%3 == 0 { raw.push(b'/'); }
            raw.extend_from_slice(self.pick(parts));
            if self.next()%8==0 { raw.push(index as u8); }
        }
        if index%65537==0 { raw.resize(4096, b'x'); }
    }
    fn lines(&mut self, text: &mut String, index: usize) {
        text.clear();
        for _ in 0..self.next()%8 {
            text.push_str(self.pick(&["cargo:rerun-if-changed=","cargo::rerun-if-changed=",
                "cargo:rerun-if-env-changed=","cargo::rerun-if-env-changed=",
                "cargo:rerun-if-changed","cargo:::rerun-if-changed=","x: ","",": ","\r"]));
            for _ in 0..self.next()%5 {
                text.push_str(self.pick(&["\r"," ","\\ ","a\\","z: ","a=b","x.rs","..","",":",
                    "×","茶🌱","LIBC_BUILD_VERBOSE","ICU4X_DATA_DIR","RUSTC_BOOTSTRAP",
                    "RUST_LIBC_UNSTABLE_FREEBSD_VERSION","\\","/","unknown"]));
            }
            if self.next()%5==0 { text.push((index as u8) as char); }
            text.push_str(self.pick(&["","\n","\r\n","\r","\n\n"]));
        }
        if index%65537==0 { text.push_str(&"X".repeat(8192)); }
    }
}

fn main() {
    let mut rng = Random(0x451a_42cd_6b17_0191);
    let mut raw = Vec::new();
    let mut child = Vec::new();
    let mut text = String::new();
    let mut buf = Vec::new();
    let mut words = Vec::new();
    let mut completed=0;
    for i in 0..1_000_000 {
        rng.path(&mut raw, i);
        rng.path(&mut child, i+1);
        rng.lines(&mut text, i);
        let path=Path::new(OsStr::from_bytes(&raw));
        let name=Path::new(OsStr::from_bytes(&child));
        buf.resize(raw.len()+child.len()+text.len()+256,0);
        words.resize(text.len()+2,0);
        let verify = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let n=k::at_audit_normalize(&raw,&mut buf).unwrap();
            let normalized=audit::normalize(path);
            assert_eq!(&buf[..n as usize], normalized.as_os_str().as_bytes(),"normalize");
            let got=k::at_audit_record(&raw,&mut buf).unwrap();
            match audit::record(path) {
                Ok(output)=>assert_eq!(&buf[..got as usize],output.as_os_str().as_bytes(),"record"),
                Err(e)=>{
                    assert!(got<0);
                    let n=k::at_audit_record_error(got,&mut buf).unwrap();
                    assert_eq!(&buf[..n as usize],e.to_string().as_bytes(),"record error");
                }
            }
            for (mode,want) in [Some(path.join(name)),path.parent().map(Path::to_owned),
                Some(path.with_file_name("run").join("stdout")),Some(path.with_file_name("output"))]
                .into_iter().enumerate() {
                let n=k::at_audit_location(mode as u32,&raw,&child,&mut buf).unwrap();
                match want {
                    Some(value)=>assert_eq!(&buf[..n as usize],value.as_os_str().as_bytes(),"location {mode}"),
                    None=>assert_eq!(n,-1)
                }
            }
            let parent=path.components().any(|c| c==std::path::Component::ParentDir);
            let phase=k::at_audit_visit(0,&raw,&[],&[],&[],false).unwrap();
            assert_eq!(phase,if parent {1} else {2});
            assert_eq!(k::at_audit_visit(1,&[],&child,&[],&raw,true).unwrap(),if path==name {2} else {10});
            assert_eq!(k::at_audit_visit(6,&[],&[],&child,&raw,true).unwrap(),if path.starts_with(name) {9} else {12});
            let data=text.as_bytes();
            let n=k::at_audit_environment(data,&mut buf).unwrap();
            let want=audit::check_build_environment(&text).err().map(|e| e.to_string()).unwrap_or_default();
            assert_eq!(&buf[..n as usize],want.as_bytes(),"environment");
            let n=k::at_audit_directives(data,&mut words).unwrap();
            let mut ranges=words[..n as usize].chunks_exact(2);
            for p in text.lines().filter_map(|l|l.strip_prefix("cargo:rerun-if-changed=")
                .or_else(|| l.strip_prefix("cargo::rerun-if-changed="))) {
                let pair=ranges.next().unwrap();
                assert_eq!(&data[pair[0] as usize..pair[1] as usize],p.as_bytes(),"directive");
            }
            assert_eq!(ranges.len(),0);
            let count=k::at_audit_rule(data,&mut buf,&mut words).unwrap();
            match audit::sources(&text) {
                Ok(paths)=>{
                    assert_eq!(count,paths.len() as i64);
                    let mut start=0;
                    for (item,&end) in paths.iter().zip(&words) {
                        assert_eq!(&buf[start..end as usize],item.as_os_str().as_bytes(),"rule");
                        start=end as usize;
                    }
                }
                Err(e)=>{
                    assert_eq!(count,-1);
                    let n=k::at_audit_rule_error(&mut buf).unwrap();
                    assert_eq!(&buf[..n as usize],e.to_string().as_bytes());
                }
            }
        }));
        if let Err(e)=verify {
            eprintln!("first differing input {i} path={raw:?} name={child:?} text={text:?}");
            std::panic::resume_unwind(e);
        }
        completed+=1;
    }
    println!("{completed}");
}
