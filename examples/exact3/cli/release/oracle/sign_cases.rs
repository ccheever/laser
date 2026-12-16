#![allow(dead_code)]
use std::{io, path::Path, ffi::OsStr, os::unix::{ffi::OsStrExt,process::ExitStatusExt},
    process::{Command,ExitStatus}, hint::black_box};
mod k {include!(env!("XCLI_BINDINGS"));}
include!("reader.rs");
include!("stock_sign.rs");
include!("sign.rs");

fn check(i:usize,typed:bool) -> (Vec<Vec<u8>>, Result<(),exact_apple_stamp::StampError>) {
    let names: &[&[u8]]=&[b"app.app",b"device bundle.app",b"\xff.app",b"--relative"];
    let bundle=Path::new(OsStr::from_bytes(names[i%4]));
    let entitlements=Path::new(OsStr::from_bytes(names[(i+1)%4]));
    let mut args=vec![];
    let run=|cmd:&mut Command| {
        args.push(cmd.get_program().as_bytes().to_vec());
        args.extend(cmd.get_args().map(|v|v.as_bytes().to_vec()));
        match i/4 {
            0 => Ok(ExitStatus::from_raw(0)),
            1 => Ok(ExitStatus::from_raw(256)),
            2 => Ok(ExitStatus::from_raw(127<<8)),
            3 => Ok(ExitStatus::from_raw(15)),
            4 => Err(io::Error::from_raw_os_error(2)),
            5 => Err(io::Error::from_raw_os_error(13)),
            6 => Err(io::Error::other("write 💡".repeat(100))),
            _ => Err(io::Error::other("")),
        }
    };
    let value=if typed { sign_bundle(bundle,entitlements,run) } else { stock(bundle,entitlements,run) };
    (args,value)
}
fn main() {
    if let Some(arm)=std::env::args().nth(1) {
        let start=std::time::Instant::now();
        for i in 0..4096 { let _=black_box(check(black_box(i%32),arm=="adapter")); }
        println!("{} 4096",start.elapsed().as_nanos());
        return
    }
    for (unsigned,macos,expected) in [(true,true,0),(true,false,0),(false,true,1),(false,false,2)] {
        assert_eq!(k::xcli_sign_choice(unsigned,macos).unwrap(),expected)
    }
    for i in 0..32 {
        let original=check(i,false);
        assert_eq!(original.0.len(),7);
        assert_eq!(original,check(i,true));
    }
    println!("32")
}
