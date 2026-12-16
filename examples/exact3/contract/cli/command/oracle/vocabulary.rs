#[path="abi/dispatch.rs"]
mod dispatch;
#[path="vocabulary/abi/tryout.rs"]
mod vocab;

fn main() {
    let bin=std::env::args().nth(1).unwrap();
    for args in [&["vocab","--help"][..],&["vocab","text"],&["vocab","--json","text"],
                 &["vocab","text","not-a-term"],&["vocab","width","height"]] {
        let expected=std::process::Command::new(&bin).args(args).output().unwrap();
        let bytes:Vec<u8>=args.iter().flat_map(|s|s.bytes().chain([0])).collect();
        let mut job=[0;10];
        assert_eq!(dispatch::cli_main(&bytes,&mut job).unwrap(),0);
        assert_eq!(job[8],11);
        let mut out=vec![0;expected.stdout.len()];
        let mut err=vec![0;expected.stderr.len()];
        let mut info=vec![0;4+2*args.len()];
        let n=vocab::cli_vocab_run(&bytes[job[9] as usize..],&mut out,&mut err,&mut info).unwrap();
        assert_eq!(n,expected.stdout.len() as i64);
        assert_eq!(expected.status.code(),Some(info[0] as i32));
        assert_eq!(out,expected.stdout);
        assert_eq!(err,expected.stderr);
        println!("matched {args:?} {n}");
    }
}
