use sha2::{Digest, Sha256};
use serde_json::Value;
include!("original.rs");
include!("packet.rs");

fn more() {
    // Resolve the manifest path through the linked, unmodified library.
    let dir = std::env::current_dir().unwrap().join("fixture");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("app.forma"), DESIGN).unwrap();
    std::fs::write(dir.join("app.contract"), "component App\n  view\n    text \"a\"\n").unwrap();
    assert_eq!(contract::design_path(&dir.join("app.contract")), Some(dir.join("app.forma")));
    for n in [0, 1, 30, 55, 56, 63, 64, 65, 127, 128, 129, SMALL.len()] {
        let input=&SMALL.as_bytes()[..n];
        println!("digest {} {}",hex(input),digest(input));
    }
    let raw: Vec<u8>=(0..=255).collect();
    println!("digest {} {}",hex(&raw),digest(&raw));
    let mut requests=vec!["".to_owned(),"\u{a0}\t".to_owned(),"[]".to_owned(),"1".to_owned(),
        "{".to_owned(),r#"{"method":"hello","method":null}"#.to_owned(),
        r#"{"method":"hello","method":"\u0075ses","nested":{"method":"undo"}}"#.to_owned(),
        r#"{"method":"import-plan","marks":[]}"#.to_owned(),
        r#"{"method":"import-plan","marks":[],"source":"no"}"#.to_owned(),
        r#"{"method":"import-plan","marks":[],"sources":[]}"#.to_owned(),
        r#"{"method":"import-plan","marks":[],"baseline":1}"#.to_owned()];
    let names=["hello","describe","resolve","explain","uses","propose","scrub-fold","transaction","undo","compare","revert-plan","import-plan","export"];
    for name in names.into_iter().chain(["","unknown","longer than sixteen characters"]) {
        requests.push(format!(r#"{{"method":"{name}"}}"#));
    }
    for line in requests {
        let tag=if line.trim().is_empty(){15}else{
            match serde_json::from_str::<Value>(&line) {
                Err(_) => 16, Ok(v) if !v.is_object()=>17,
                Ok(v)=>match v["method"].as_str(){
                    Some("import-plan") if !marks_only(&v)=>0,
                    m=>names.iter().position(|n|Some(*n)==m).map_or(0,|i|i+1)
                }
            }
        };
        println!("route {} {tag}",hex(line.as_bytes()));
    }
    for args in [vec![],vec!["--help"],vec!["check"],vec!["check","fixture"],vec!["eval","fixture"],
        vec!["eval","--mode","dark-style=dim","fixture"],vec!["eval","fixture","--mode","dark-style=dim"],
        vec!["fmt","--check","fixture"],vec!["fmt","fixture"],vec!["ir","fixture"],vec!["ir","fixture","-o","a.json"],
        vec!["ir","fixture","--mode","a"],vec!["fmt","--check","--check","fixture"],vec!["check","x","y"],
        vec!["unknown","x"],vec!["check","-h","x"],vec!["check","--mode"],vec!["serve"],vec!["serve","fixture","--stdio"],
        vec!["serve","--stdio","fixture"],vec!["import-plan"],vec!["import","css"],vec!["import"],vec!["gen"],vec!["export"]] {
        let output=std::process::Command::new(std::env::var_os("CONTRACT").unwrap())
            .arg("forma").args(&args).output().unwrap();
        let mut path=0;
        let mut flag=0;
        let status=match args.first().copied() {
            Some("serve") if output.status.success()=>{path=args.iter().position(|x|*x=="fixture").unwrap();5}
            Some("serve")=>4,
            Some("import-plan")=>6,Some("import") if args.get(1)==Some(&"css")=>7,
            Some("import")=>8,Some("gen")=>9,Some("export")=>10,
            _ if output.stdout.starts_with(b"usage:")=>if output.status.success(){1}else{2},
            _ if output.stderr.starts_with(b"usage:")=>3,
            _=>{
                assert_ne!(output.status.code(),Some(2),"{args:?} {:?}",output.stderr);
                path=args.iter().position(|x|*x=="fixture").unwrap();
                flag=args.iter().position(|x|matches!(*x,"--check"|"dark-style=dim"|"a.json")).unwrap_or(args.len());
                11+["check","eval","ir","fmt"].iter().position(|v|v==&args[0]).unwrap()
            }
        };
        println!("argv {} {status} {path} {flag}",hex(&packet(0,0,&args)));
    }
}
