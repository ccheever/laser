// Native-only effect comparison against the pinned sources.rs counterpart.
use std::{fs, path::{Path,PathBuf},io::{self,Read}};
#[path="stock/launch.rs"] mod reference;
mod adapter {
    include!("order.rs");
    include!("launch_windows.rs");
    include!("order_check.rs");
    pub(crate) mod k { include!("host_abi.rs"); }
    pub(crate) fn render(f:impl Fn(&mut [u8])->Result<u64,k::LaserError>)->String{
        let mut bytes=vec![0;f(&mut []).unwrap() as usize];
        assert_eq!(f(&mut bytes).unwrap(),bytes.len() as u64);
        String::from_utf8(bytes).unwrap()
    }
}
include!("sources.rs");

// Exercise the actual sources.rs caller without invoking the cache or
// calling ordered directly. Invert only the instrumented comparator to
// distinguish using its result from sorting the same values again in Rust.
fn source_order() {
    let app=Path::new("witness");
    let dir=app.join("modules/test/apple/launch");
    fs::create_dir_all(&dir).unwrap();
    for name in ["z.swift","ignored.txt","a.swift","b.swift"] {
        fs::write(dir.join(name),"").unwrap();
    }
    let names=["test".to_string()];
    let mut expected=reference::sources(app,&names).unwrap();
    if std::env::var_os("MAC_REVERSE_ORDER").is_some() { expected.reverse(); }
    let result=sources(app,&names).unwrap();
    let calls=adapter::order_returns();
    assert!(calls>0,"launch sources bypassed mac_launch_order");
    assert_eq!(result,expected,"launch sources discarded mac_launch_order");
    println!("{calls}");
}

fn launch() {
    use std::os::unix::{fs::symlink,ffi::OsStrExt};
    let app=Path::new("app");
    fs::create_dir(app).unwrap();
    let mut n=0;
    let mut check=|names:&[&str]| {
        let names:Vec<String>=names.iter().map(|s|s.to_string()).collect();
        let expected=reference::sources(app,&names);
        let actual=sources(app,&names);
        assert_eq!(actual,expected,"case {n}");
        assert_eq!(sources_batched(app,&names,1,2),expected,"windowed case {n}");
        n+=1;
    };
    check(&[]);
    let mut dir=app.to_owned();
    for component in ["modules","sample","apple","launch"] {
        check(&["sample"]);
        dir.push(component);
        fs::create_dir(&dir).unwrap();
    }
    check(&["sample"]);
    for file in [".swift","ignored.SWIFT","a.txt","z.swift","é.swift","a.swift","0.swift"] {
        fs::write(dir.join(file),"").unwrap();
        check(&["sample"]);
    }
    fs::create_dir(dir.join("dir.swift")).unwrap();
    check(&["sample"]);
    fs::remove_dir(dir.join("dir.swift")).unwrap();
    let bad=dir.join(std::ffi::OsStr::from_bytes(b"bad\xff.swift"));
    let mut protocol = 0;
    match fs::write(&bad,"") {
        Ok(())=>{
            check(&["sample"]);
            fs::remove_file(&bad).unwrap();
        }
        Err(e)=>{
            // APFS refuses this filename before read_dir can see it.
            assert!(cfg!(target_os="macos") && e.raw_os_error()==Some(92));
            let mut state=[6,0];
            let bytes=bad.as_os_str().as_bytes();
            assert_eq!(adapter::k::mac_launch_step(1,bytes,&mut state).unwrap(),7);
            assert_eq!(adapter::k::mac_launch_step(1,bytes,&mut state).unwrap(),10);
            protocol += 1;
        }
    }
    symlink("a.swift",dir.join("link.swift")).unwrap();
    check(&["sample"]);
    fs::remove_file(dir.join("link.swift")).unwrap();
    symlink("sample",app.join("modules/other")).unwrap();
    check(&["sample","other"]);
    fs::remove_file(app.join("modules/other")).unwrap();
    let other=app.join("modules/other/apple/launch");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("b.swift"),"").unwrap();
    check(&["sample","other"]);
    check(&["other","sample"]);
    println!("{n} {protocol}");
}

fn windows() {
    let mut n=0;
    for names in [
        vec!["a"],vec!["a0","a","a00","a000"],vec!["a000","a0","a","a00"],
        vec!["abc","abd","abc"],vec!["abc","abc0"],vec!["a000","a000"],
        vec![""],vec!["aa",""],vec!["a3B"],vec!["9"],vec!["aé"],
        vec!["zz","zz0","zz1","zz2","zz3","zz4","zz5","zz6","zz7"],
    ] {
        let names:Vec<_>=names.into_iter().map(str::to_owned).collect();
        let expected=reference::validate(&names).is_ok();
        for width in 1..=8 {
            assert_eq!(adapter::validate_windows(&names,width),expected,"{names:?} {width}");
            if expected {
                let mut swift="prefix".to_owned();
                reference::emit(&names,&mut swift);
                let mut template="prefix".to_owned();
                reference::emit(&[],&mut template);
                template.push_str("tail");
                assert_eq!(adapter::launch_windows(template,&names,width),swift+"tail");
            }
            n+=1;
        }
    }
    let names=vec!["a".repeat(adapter::WINDOW+1),"a".repeat(adapter::WINDOW)];
    assert!(!adapter::fits(&names,adapter::WINDOW));
    assert_eq!(adapter::validate_windows(&names,adapter::WINDOW),reference::validate(&names).is_ok());
    assert_eq!(sources(Path::new("app"),&names),reference::sources(Path::new("app"),&names));
    println!("{}",n+1);
}

fn scale() {
    use std::time::Instant;
    use adapter::k;
    for n in [1_000usize, 10_000, 50_000] {
        let names: Vec<_> = (0..n).map(|mut i| {
            let mut s = String::from("m");
            for _ in 0..4 {
                s.push((b'a' + (i % 26) as u8) as char);
                i /= 26;
            }
            s
        }).collect();
        let mut packet = Vec::new();
        for name in &names {
            packet.extend((name.len() as u32).to_le_bytes());
            packet.extend(name.as_bytes());
        }
        let start = Instant::now();
        let expected = reference::validate(&names);
        let rust = start.elapsed();
        let start = Instant::now();
        let valid = k::mac_launch_valid(&packet).unwrap();
        let elapsed = start.elapsed();
        assert!(valid && expected.is_ok());
        println!("validate {n} {} {}", rust.as_nanos(), elapsed.as_nanos());
        packet.extend_from_within(..9);
        let mut duplicate = names.clone();
        duplicate.push(names[0].clone());
        assert_eq!(k::mac_launch_valid(&packet).unwrap(), reference::validate(&duplicate).is_ok());

        let paths: Vec<_> = names.iter().rev()
            .map(|name| PathBuf::from(format!("modules/app/apple/launch/{name}.swift"))).collect();
        let mut expected = paths.clone();
        let start = Instant::now();
        expected.sort();
        let rust = start.elapsed();
        let start = Instant::now();
        let actual = adapter::ordered(paths);
        let elapsed = start.elapsed();
        assert_eq!(actual, expected);
        println!("order {n} {} {}", rust.as_nanos(), elapsed.as_nanos());
    }
}

fn main(){
    match std::env::args().nth(1).as_deref() {
        Some("windows") => return windows(),
        Some("sources") => return source_order(),
        Some("order") => return println!("{}", adapter::check_order()),
        Some("scale") => return scale(),
        _ => {}
    }
    launch();
    let mut input=Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    for len in [0,1,55,56,63,64,65,119,120,127,128,129,8191,8192,8193,65539,1048577] {
        for size in [1,7,63,64,65,8192,32768] {
            if size==1 && len>65539 {continue}
            let mut state=[0;75];
            let mut digest=[0;64];
            for part in input[..len].chunks(size) {
                assert_eq!(adapter::k::mac_digest_step(part,false,&mut state,&mut digest).unwrap(),1);
            }
            assert_eq!(adapter::k::mac_digest_step(&[],true,&mut state,&mut digest).unwrap(),2);
            println!("{len} {size} {}",std::str::from_utf8(&digest).unwrap());
        }
    }
}
