// The generated executable includes the private Rust functions verbatim.
// Only the four borrowed Sources fields used by encode_admission are needed.
use contract::plan_digest;
use exact_plan::{Plan, StrId, Opcode};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};
use std::{path::{Path,PathBuf},os::unix::ffi::OsStrExt,ffi::OsStr};

#[derive(Default)]
struct Sources {
    package_admission: Vec<SavedPackage>,
    linked_locals: BTreeSet<String>,
    admission_importer: PathBuf,
    admission_root: PathBuf,
}

fn path(b: &[u8]) -> &Path { Path::new(OsStr::from_bytes(b)) }
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

fn vector(name: &str, a: &[u8], b: &[u8], answer: &[u8]) {
    println!("{}\t{}\t{}\t{}",name,hex(a),hex(b),hex(answer));
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn text(&mut self, i: usize) -> String {
        let parts = ["", "/", "//", ".", "./", "../", "..", "p", "\\", ":", "q/", "@pkg", "@", "🚀", "\0", "\n", "\"", "~", "ß", "\t", "\r", "0", "local/", "α"];
        let mut out = String::new();
        if i%31==0 { out.push(char::from((i/31) as u8)); }
        for _ in 0..(self.next()%9) { out.push_str(parts[self.next()%parts.len()]); }
        if i%100_003==42 { out.push_str(&"x".repeat(65535)); }
        out
    }
}

fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut random=Random(0xf16a_7b39_42cd_7a98);
    let mut out=vec![0;4096];
    let mut plan=Plan::default();
    plan.strings.push("pkg");
    plan.strings.push("fire");
    plan.module_events.push(exact_plan::ModuleEventsRow{
        extension:StrId(0),package:StrId(0),declared:StrId(1),action:exact_plan::ActionsId(0),
        raised:StrId(0),hold:1,budget:0
    });
    let local=StrId(plan.strings.len() as u32); plan.strings.push("local/demo");
    let view=StrId(plan.strings.len() as u32); plan.strings.push("local-s4-demo-open");
    let op=StrId(plan.strings.len() as u32); plan.strings.push("read");
    let request=StrId(plan.strings.len() as u32); plan.strings.push("schema:core:stamp");
    let sub=StrId(plan.strings.len() as u32); plan.strings.push(r#"{"owner":"owner"}"#);
    plan.views.push(exact_plan::ViewsRow{tag:view,package:local,extension:StrId(0),displayed:false,binds:StrId(0),agent:StrId(0)});
    plan.sources.push(exact_plan::SourcesRow{name:op,params:exact_plan::SourceParamsRange{start:0,len:0},ty:exact_plan::TypesId(0)});
    plan.modules.push(exact_plan::ModulesRow{source:exact_plan::SourcesId(0),extension:StrId(0),package:StrId(0),
        declared:op,send:false,live:false,request,sync:StrId(0),substitute:sub});
    let mut seen=0;
    for i in 0..count {
        let a=random.text(i);
        let b=random.text(i+79);
        let mut raw=a.as_bytes().to_vec();
        if i%3==0 { raw.push(i as u8); }
        if i%4==0 { raw.push(0xff); }
        let mut other=b.as_bytes().to_vec();
        if i%2==0 { other=[&raw[..],b"/",&other[..]].concat(); }
        let room=1024+8*(raw.len()+other.len());
        if room>out.len() { out.resize(room,0); }
        let p=path(&raw);
        let n=cli_k::cli_package_admission_path(&raw,&mut out).unwrap();
        assert_eq!(&out[..n as usize],contract::package_admission_path(p).as_os_str().as_bytes(),"{i} {raw:?}");
        let n=cli_k::cli_targets_relative(&raw,&other,&mut out).unwrap();
        let rel=relative_source_root(p,path(&other));
        let want=rel.map(|q| [&[1][..], q.as_os_str().as_bytes()].concat()).unwrap_or_default();
        assert_eq!(&out[..n as usize],want,"{i} {raw:?} {other:?}");
        let n=cli_k::cli_targets_portable_path(a.as_bytes(),&mut out).unwrap();
        let portable=portable_path(Path::new(&a));
        assert_eq!(&out[..n as usize],portable.as_bytes(),"{i} {a:?}");
        if i<32 {
            vector("relative",&raw,&other,&want);
            vector("portable_path",a.as_bytes(),&[],portable.as_bytes());
        }
        let (left,right)=implemented(&a);
        let at=cli_k::cli_targets_implemented(a.as_bytes()).unwrap() as usize;
        assert_eq!((&a[..at],a.get(at+1..).unwrap_or_default()),(left,right),"{i} {a:?}");
        assert_eq!(cli_k::cli_targets_portable_relative(a.as_bytes(),i%2==0).unwrap(),
                   portable_relative(&a,i%2==0),"{i} {a:?}");
        let n=cli_k::cli_preflight_segment(a.as_bytes(),&mut out).unwrap();
        assert_eq!(&out[..n as usize],segment(&a).as_bytes(),"{i} {a:?}");
        if std::str::from_utf8(&raw).is_err() {
            assert_eq!(cli_k::cli_targets_portable_path(&raw,&mut out).unwrap(),-2);
            assert!(!cli_k::cli_targets_portable_relative(&raw,true).unwrap());
            assert_eq!(cli_k::cli_targets_implemented(&raw).unwrap(),u32::MAX);
        }
        let version=format!("{}.{}.{}",i%7,(i/7)%13,i/91);
        let range=match i%10 {
            0=>format!("^{}.{}",i%5,i%13),
            1=>format!("{} - {}",i%7,i%11),
            2=>format!(">= {}.0.0 < {}.0.0",i%7,i%9),
            3=>format!("~{}.{}.0 || 0.x",i%3,i%11),
            4=>format!("v{version}"),
            5=>format!(">={version}"),
            6=>format!("{}.*",i%4),
            7=>format!("= {}.{}",i%7,i%13),
            8=>format!("<= {}",i%9),
            _=>String::new(),
        };
        let expected=satisfies(&version,&range).unwrap();
        assert_eq!(cli_k::cli_targets_satisfies(version.as_bytes(),range.as_bytes()).unwrap(),
                   u32::from(expected),"{i} {version} {range}");
        let hold=random.next() as u32;
        let mut row=json!({"event":a,"raised":b,"hold":hold,"send":a,"source":b});
        match i%7 {
            0 => row["hold"]=json!(hold as f64),
            1 => row["budget"]=json!(1),
            2 => row["budget"]=json!(-1),
            3 => row["event"]=json!(false),
            4 => row["raised"]=Value::Null,
            5 => row["hold"]=json!(u64::MAX),
            _=>()
        }
        let mut declaration=json!({"names":[null,row]});
        if i%17==0 { declaration["names"]=Value::Null; }
        let call=CompiledCall{package:"pkg",operation:&a,owner:None,schema:(i%4==0).then_some("x"),send:i%3==0};
        let event=CompiledEvent{package:"pkg",name:&a,raised:&b,hold,budget:u32::from(i%6==0)};
        for (packet,answer) in [(call_packet(&declaration,&call),declares_call(&declaration,&call)),
                                (event_packet(&declaration,&event),declares_event(&declaration,&event))] {
            assert_eq!(cli_k::cli_targets_declares(&packet).unwrap(),answer,"{i} {packet:?}");
            if i<24 { vector("declares",&packet,&[],&[answer.into()]); }
        }
        let mut sources=Sources{admission_root:PathBuf::from(&a),admission_importer:PathBuf::from(&b),..Default::default()};
        if i%2==0 { sources.linked_locals.insert(a.clone()); }
        if i%7!=0 {
            sources.package_admission.push(SavedPackage{
                name:if i%3==0 {"local/demo"}else{"pkg"}.into(),
                digest:if i%5==1 {"stamp".into()}else{b.clone()},
                owner:Some(if i%4==1 {"owner"}else{"unused"}.into()),
                operations:[a.clone(),"fire".into(),"read".into(),"open".into()].into(),
                events:[("pkg".into(),"fire".into()),("other".into(),a.clone())].into(),
                path:vec![PackageStep::source(&a),PackageStep::view(&b),PackageStep::data(&a,b.clone())],
                implementations:if i%3==0 { [(a.clone(),b.clone())].into() } else { BTreeMap::new() },
                web_provider:(i%4!=0).then(|| ProviderIdentity{name:a.clone(),digest:b.clone()}),
                selected_provider:None
            });
        }
        let decl=(i%3==0).then(||b.clone());
        let entry=(i%2==1).then_some(&plan);
        let packet=admission_packet(&sources,"app",entry,decl.as_deref());
        let expected=encode_admission(&raw,&sources,"app",entry,decl);
        if out.len()<expected.len() { out.resize(expected.len(),0); }
        let n=cli_k::cli_targets_admission(&packet,&raw,&mut out).unwrap();
        assert_eq!(n,expected.len() as i64,"{i} {raw:?} {packet:?} {expected}");
        assert_eq!(&out[..n as usize],expected.as_bytes(),"{i} {raw:?} {packet:?}");
        if i<14 {
            vector("admission",&packet,&raw,expected.as_bytes());
            assert_eq!(cli_k::cli_targets_admission(&packet,&raw,&mut out[..expected.len()-1]).unwrap(),-1);
        }
        seen+=1;
    }
    println!("passed {seen}");
}
