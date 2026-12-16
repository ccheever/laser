#[path="abi/dispatch.rs"]
mod k;
use std::process::{Command,ExitCode};
mod build;

type View = (Option<String>,Option<String>,u32,Option<String>,Option<String>);
thread_local! {static ROW: std::cell::RefCell<Option<View>>=const {std::cell::RefCell::new(None)};}
fn observed(input: Option<&str>, output: Option<&str>, flags:u32, name:Option<&str>,target:Option<&str>) -> ExitCode {
    ROW.with(|r|r.replace(Some((input.map(str::to_owned),output.map(str::to_owned),
        flags,name.map(str::to_owned),target.map(str::to_owned)))));
    ExitCode::from(42)
}

fn compare(args:&mut [String]) -> (usize,u32,Option<View>) {
    // Rust's empty strings can share the same dangling pointer.
    // Give each a distinct allocation before observing borrowed offsets.
    for arg in args.iter_mut() {
        if arg.is_empty() { arg.reserve(1); }
    }
    let id = args.first().and_then(|s| VERBS.iter().position(|&v|v==s)).unwrap_or(0);
    let tail = args.get(1..).unwrap_or_default();
    let code=match id {
        0 => if args.len()==1 && matches!(args[0].as_str(),"--help"|"-h") {ExitCode::SUCCESS} else {ExitCode::from(2)},
        1 => {
            if matches!(tail,[v] if v=="--help" || v=="-h") {ExitCode::SUCCESS}
            else if build::observe(tail).is_some() {ExitCode::from(42)}
            else if tail.iter().any(|a|a=="--json") {ExitCode::from(3)}
            else {ExitCode::from(2)}
        }
        2 => check_cmd(tail),
        3 => preflight(tail),
        5 => symbols(tail),
        6 => sources(tail),
        7 => fmt(tail),
        8 => tests(tail),
        9 => lean(tail),
        12 => previews_cmd(tail),
        13 => why_cmd(tail),
        14 => gallery(tail),
        16 => types(tail,"types","app.d.ts"),
        17 => types(tail,"rust","shapes.rs"),
        _=>ExitCode::from(42),
    };
    let action=if code==ExitCode::from(42) {0}
        else if code==ExitCode::SUCCESS {1}
        else if code==ExitCode::from(3) {3}
        else if code==ExitCode::from(4) {4}
        else {2};
    let bytes:Vec<u8>=args.iter().flat_map(|a|a.bytes().chain([0])).collect();
    let mut job=[0;10];
    let actual=k::cli_main(&bytes,&mut job).unwrap();
    assert_eq!((id,action),(job[8] as usize,actual as u32),"{args:?}");
    if id!=0 { assert_eq!(job[9] as usize,args[0].len()+1); }
    let row=ROW.with(|r|r.take());
    if let Some(expected)=&row {
        let get = |i:usize| (job[i]!=u32::MAX).then(|| {
            let at=job[9] as usize + job[i] as usize;
            std::str::from_utf8(&bytes[at..]).unwrap().split_once('\0').unwrap().0.to_owned()
        });
        let name=if id==9 {Some(get(4).unwrap_or_else(||"program".into()))} else {get(4)};
        let parsed=(get(0),get(1),job[2],name,get(7));
        assert_eq!(&parsed,expected,"{args:?}");
    } else if id==1 && action==0 {
        assert_eq!(job[..8],build::observe(tail).unwrap(),"{args:?}");
    }
    if action!=0 {
        assert_eq!((job[0],job[1]),(if action==1||action==3 {1}else{2},if action==1{0}else{2}),"{args:?}");
    }
    (id,action,row)
}

fn main() {
    let bin=std::env::args().nth(1).unwrap();
    if bin.parse::<usize>().is_err() {
        let cases:Vec<Vec<String>>=serde_json::from_str(include_str!("dispatch.json")).unwrap();
        let mut seen=std::collections::BTreeSet::new();
        for mut args in cases {
            let (id,action,row)=compare(&mut args);
            let message=if action!=0 && seen.insert((id,action)) {
                let r=Command::new(&bin).args(&args).output().unwrap();
                assert_eq!(r.status.code(),Some(if action==1 {0} else {2}));
                if action==1 || action==3 {
                    assert!(r.stderr.is_empty());
                    String::from_utf8(r.stdout).unwrap()
                } else {
                    assert!(r.stdout.is_empty());
                    String::from_utf8(r.stderr).unwrap()
                }
            } else {String::new()};
            std::println!("{}",serde_json::json!([args,id,action,message,row]));
        }
        return;
    }
    compare(&mut ["build".into(), "--stdin-as".into(), String::new(), String::new()]);
    let mut seed=0x5ca1e7u64;
    let mut pick=|n:usize|{seed=seed.wrapping_mul(0x5851f42d4c957f2d).wrapping_add(1); (seed>>32) as usize % n};
    let words=["","x","φ","--help","-h","-o","--name","--components","--editor","--stdin",
               "--verify","--stdin-as","--filter","--json","--check","--fix","--uses","--stdout",
               "--canonical","--target","ios","--map","--dev","\n","\u{1}","-","x\ny","--entry"];
    let mut counts=[0usize;5];
    for i in 0..bin.parse::<usize>().unwrap() {
        let mut args=vec![VERBS[i%VERBS.len()].to_owned()];
        for _ in 0..pick(9) {args.push(words[pick(words.len())].to_owned());}
        let (_,action,_)=compare(&mut args);
        counts[action as usize]+=1;
    }
    std::println!("{} {:?}",counts.iter().sum::<usize>(),counts);
}
