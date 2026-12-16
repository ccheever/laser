//! Generated comparisons use the original audit functions and the release ABI.
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::{Path, PathBuf}};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "abi/catalogue.rs"]
mod k;
include!("environment_reference.rs");

mod audit {
    use super::*;
    include!("audit_reference.rs");

    pub(super) fn tier(sim:bool)->Option<PathBuf> {tier_prebuilt(sim)}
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
    let mut compile_rng=Random(0xbc52_89b5_3028_7cec);
    let mut config_rng=Random(0x8275_3280_7fc0_0611);
    let mut extra_rng=Random(0x1837_0977_aa44_2019);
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
        compile_options(&mut compile_rng,path);
        extra(&mut extra_rng,path,i);
        config_and_tier(&mut config_rng,&raw,i);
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

mod recipe_reference {
    use super::{Path,PathBuf};
    #[derive(Debug)]
    enum Failure {Internal(String)}
    impl From<&str> for Failure {
        fn from(text:&str)->Self {Failure::Internal(text.to_owned())}
    }
    type Result<T> = std::result::Result<T,Failure>;
    include!("catalogue_reference.rs");
    include!("recipe_reference.rs");

    pub(super) fn options(workspace:&Path, args:&[String], data:&[u8], cuts:&[u32], config:bool) {
        use crate::k;
        let mut index=[u32::MAX];
        let mut out=vec![0;data.len()+workspace.as_os_str().len()+128];
        let n=k::at_catalogue_option(data,cuts,config,&mut index,&mut out).unwrap();
        assert_eq!(index[0] as usize,cargo_options_end(args));
        assert_eq!(&out[..n as usize],if config {"--config"} else {"--message-format=json"}.as_bytes());
        let raw=workspace.as_os_str().as_encoded_bytes();
        let n=k::at_catalogue_wrapper(data,cuts,raw,&mut out).unwrap();
        let release=recipe_configs(args).any(|s|s=="toolchain/device/release.toml");
        let (tag,path)=match (release,workspace.parent()) {
            (false,_)=>(0,PathBuf::new()),
            (true,None)=>(4,PathBuf::from("archive directory needs a parent")),
            (true,Some(parent))=>(1,parent.join("device-link-inputs"))
        };
        assert_eq!((out[0],&out[1..n as usize]),(tag,path.as_os_str().as_encoded_bytes()),
            "target={workspace:?} args={args:?}");
    }

    pub(super) fn compare(workspace:&Path,args:&[String],data:&[u8],cuts:&[u32]) {
        let expected=evaluate(workspace,args,data,cuts);
        assert_eq!(expected,linked::call(workspace,args,data,cuts),"workspace={workspace:?} args={args:?}");
    }
    mod linked {
        use super::Path;
        use crate::k as at_bridge;
        include!("recipe_linked.rs");
        pub(super) fn call(workspace:&Path,args:&[String],data:&[u8],cuts:&[u32])
                -> (Vec<u32>,Vec<u8>,Vec<u8>) {
            evaluate(workspace,args,data,cuts)
        }
    }
}

fn extra(rng:&mut Random, workspace:&Path, i:usize) {
    // Give each empty borrow an independent address, just as in recipes.rs.
    let mut argv=Vec::new();
    let mut cuts=vec![0];
    let mut data=Vec::new();
    let n=rng.next()%20;
    let prefix=if i%3==0 {6} else {0};
    for j in 0..n+prefix {
        let s=match j {
            0 if prefix>0=>"-p",
            2 if prefix>0=>"--target",
            4 if prefix>0=>"--target-dir",
            _=>rng.pick(&["-p","--","--target","--target-dir","--config","--config=",
                "--config=a=b","--config=\0","--config=🍒","--target=bad","--configs","",
                "x-y","-","--target-dir=x","/","/out/","a//b","./",".","..","/文/","😸"]),
        };
        let mut arg=String::with_capacity(s.len()+1);
        arg.push_str(s);
        if i%32749==0 && j==1 {arg.push_str(&"a-z".repeat(4096));}
        data.extend_from_slice(arg.as_bytes());
        cuts.push(data.len() as u32);
        argv.push(arg);
    }
    recipe_reference::compare(workspace,&argv,&data,&cuts);
    let mut names=Vec::new();
    for _ in 0..rng.next()%10 {
        names.extend_from_slice(rng.pick::<&[u8]>(&[b"x",b" ",b"cache:apple-device",b"cache:apple-simulator",
           b"\n",b"\t",b"\x0b",b"\xff",b"\xe2\x80","猫".as_bytes(),"\u{3000}".as_bytes(),
           "\u{200b}".as_bytes(),"\u{2009}".as_bytes(),"\u{a0}".as_bytes()]));
    }
    let name=rng.pick(&["","x","cache:apple-device","猫","cache:apple-simulator"," "]);
    // This standalone executable is single-threaded. No parent environment changes.
    std::env::set_var("EXACT_HOURLY_PREBUILT",OsStr::from_bytes(&names));
    assert_eq!(recipe_reference::declared(name),k::at_catalogue_hourly_declared(&names,name.as_bytes()).unwrap(),
        "names={names:?} name={name:?}");
}

fn config_and_tier(rng:&mut Random, raw:&[u8], i:usize) {
    let sim = rng.next()%2==1;
    let products=raw.iter().map(|&b| if b==0 {1} else {b}).collect::<Vec<_>>();
    std::env::set_var("EXACT_HOURLY_PRODUCTS",OsStr::from_bytes(&products));
    let mut path=vec![0;products.len()+64];
    let n=k::at_catalogue_tier(&products,sim,&mut path).unwrap() as usize;
    let tier=audit::tier(sim);
    assert_eq!(tier.as_deref().map(|p|p.as_os_str().as_bytes()),
        (n!=0).then(||&path[..n]),"tier input={products:?}");

    let mut log=String::new();
    for _ in 0..rng.next()%7 {
        log.push_str(rng.pick(&["","🍐 "," DEBUG cargo::context: ","main: ","\r","\0"]));
        log.push_str(rng.pick(&["load config from file path=\"","load config from file path=\"",
            "load config from file path=","","load config from file path=\"/x\" why_load=Cli"]));
        for _ in 0..rng.next()%6 {
            log.push_str(rng.pick(&["why_load=Cli","why_load=Cli "," why_load=Cli","why_load=cli","\"",
                "\" ","\\\"x","cli\n"," ","\r","\n","\u{2029}","\u{3000}","\t","C:/x","/文","x\0"]));
        }
        log.push_str(rng.pick(&["\n","\r\n","\" why_load=Cli\n",""]));
    }
    if i%65521==0 {log.push_str(&"x".repeat(8192));}
    let mut ranges=vec![0;log.len()/4+2];
    let mut error=vec![0;log.len()+128];
    let got=k::at_catalogue_configuration(log.as_bytes(),&mut ranges,&mut error).unwrap();
    match audit::cargo_configuration(&log) {
        Ok(files)=>{
            assert_eq!(got,files.len() as i64*2,"configuration {log:?}");
            for (p,pair) in files.iter().zip(ranges.chunks_exact(2)) {
                assert_eq!(p.as_os_str().as_bytes(),&log.as_bytes()[pair[0] as usize..pair[1] as usize],"configuration {log:?}");
            }
        }
        Err(e)=>{
            let want=e.to_string();
            assert_eq!(got,-1-want.len() as i64,"configuration {log:?}");
            assert_eq!(&error[..want.len()],want.as_bytes(),"configuration {log:?}");
        }
    }
}

fn compile_options(rng:&mut Random, target:&Path) {
    let mut args=Vec::new();
    let mut raw=Vec::new();
    let mut cuts=vec![0];
    for _ in 0..rng.next()%15 {
        let word=rng.pick(&["--","x","", "--config", "--config=","--config=toolchain/device/release.toml",
           "toolchain/device/release.toml","toolchain/device/release.toml/","--config","--cfg","-p","a=b"]);
        args.push(word.to_owned());
        raw.extend_from_slice(word.as_bytes());
        cuts.push(raw.len() as u32);
    }
    recipe_reference::options(target,&args,&raw,&cuts,rng.next()%2==0);
}
