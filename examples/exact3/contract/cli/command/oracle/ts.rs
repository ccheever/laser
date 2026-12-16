use std::path::Path;
mod ts {
    mod contract {
        pub use ::contract::{compile,CompileError};
        pub fn publish_plan<'a>(output:&std::path::Path,plan:&[u8],
            rows: impl IntoIterator<Item=(&'a std::path::Path,Option<&'a [u8]>)>) -> Result<(), CompileError> {
            println!("{}",serde_json::json!([output,plan,rows.into_iter().collect::<Vec<_>>()]));
            Ok(())
        }
    }
    include!("upstream_ts.rs");
    pub(super) fn observe() {
        let args: Vec<String>=std::env::args().skip(1).collect();
        if args[0]=="record-ibc" {
            let r=decode_hex(&args[1]).and_then(|b|verify_ibc_header(&b).map(|_|b));
            println!("{}",json!(r));
            return
        }
        if args[0]=="record-publication" {
            let code=(args[2]=="1").then(||vec![7,8,9]);
            let built=BuiltTs{bundle:"B".into(),manifest:"M".into(),bytecode:code};
            let sides=[(Path::new("x.foo"),b"A".as_slice()),(Path::new("y.foo"),b"Y".as_slice())];
            let dec=(args[3]=="1").then_some((Path::new("types"),b"D".as_slice()));
            publish_ts(Path::new(&args[1]),b"PLAN",&sides[..args[4].parse().unwrap()],&built,dec).unwrap();
            return
        }
        if args[0]=="record-driver" {
            println!("{}",json!(driver()));
            return
        }
        let opts=super::options(&args).unwrap();
        let source=std::env::var("TS_SOURCE").unwrap_or_else(|_|"component Hello:\n  view:\n    text \"Hello world\"\n".into());
        let plan=contract::compile(&source).unwrap();
        let names=plan.sources.iter().map(|r|plan.str(r.name)).collect::<Vec<_>>();
        let modules=plan.modules.iter().map(|r|r.source.0).collect::<Vec<_>>();
        let fetches=plan.fetches.iter().map(|r|r.source.0).collect::<Vec<_>>();
        std::fs::write("sources.json",json!([names,modules,fetches]).to_string()).unwrap();
        let result=build(&opts,&plan,Path::new(opts.input),"declare const 日: \"test\";\n");
        println!("{}", match result {
            Ok(b)=>json!([1,b.bundle,b.manifest,b.bytecode.unwrap_or_default()]),
            Err(e)=>json!([0,e.id,e.message,e.file,e.span.line,e.span.col]),
        });
    }
}
fn main(){
    if std::env::args().next().unwrap().ends_with("exact-ts-build") {
        let data=std::io::read_to_string(std::io::stdin()).unwrap();
        std::fs::write("request.json",data).unwrap();
        if let Ok(e)=std::env::var("TS_STDERR") { eprint!("{e}"); std::process::exit(1) }
        print!("{}",std::env::var("TS_REPLY").unwrap());
    } else {
        ts::observe()
    }
}
