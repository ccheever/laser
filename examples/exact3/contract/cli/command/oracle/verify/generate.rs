#[path="abi/verify.rs"]
mod k;
use std::process::ExitCode;
const USAGE: &str = include_str!("verify_usage.txt");

fn main() {
    let mut seed = 0x17c18u64;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(0x5851f42d4c957f2d).wrapping_add(1);
        (seed>>32) as usize % n
    };
    let words = ["a","file","--types","--runner-only","--prove","--walks",
                 "--steps","--walk-seed","--confirm","--help","-h","-","","φ","\r\n","\u{7f}"];
    let mut dst=[0;1024];
    let mut meta=[0;10];
    let mut paths=0;
    let mut cases=0;
    for _ in 0..1_000_000 {
        let mut args=Vec::new();
        for _ in 0..pick(11) {
            args.push(words[pick(words.len())].to_string());
        }
        let mut output=String::new();
        let mut path=None;
        let mut expected_rest=Vec::new();
        let code=parse(&args,&mut output,&mut path,&mut expected_rest);
        let packed: Vec<u8> = args.iter().flat_map(|s| s.bytes().chain([0])).collect();
        let mut call=|history:&[i64], op:u32, stream:u32, code:ExitCode, expected:&[u8]| {
            let n=k::cli_verify_run(&packed,b"/",b"",b"/a",b"",false,1,2,
                                   history,&mut meta,&mut dst).unwrap();
            assert_eq!(meta[3],op,"{args:?}");
            assert_eq!(meta[4],stream,"{args:?}");
            assert_eq!(ExitCode::from(meta[9] as u8),code,"{args:?}");
            assert_eq!(n,expected.len() as i64,"{args:?}");
            assert_eq!(&dst[..n as usize],expected,"{args:?}");
        };
        if let Some(name)=path {
            call(&[],21,0,code,name.as_bytes());
            let mut request=b"/\0cargo\0run\0-q\0-p\0contract-difftest\0--manifest-path\0/Cargo.toml\0--\0verify\0/a\0".to_vec();
            for arg in expected_rest {
                request.extend(arg.as_bytes());
                request.push(0);
            }
            call(&[1,2,0,0,0,1,2,1,0,0],23,0,code,&request);
            paths+=1;
        } else {
            call(&[],0,if code==ExitCode::SUCCESS {1} else {2},code,output.as_bytes());
        }
        cases+=1;
    }
    println!("{cases} cases {paths} paths");
}
