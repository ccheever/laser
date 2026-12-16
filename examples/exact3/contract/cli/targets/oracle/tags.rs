use std::collections::{BTreeMap,HashMap};
use preflight::transport::Wire;

// Only loader-owned loans are stood in here. The decision, lookup,
// diagnostic text and span selection run in the unmodified method.
#[derive(Clone,Copy,Hash,PartialEq,Eq)]
enum Kind { Component }
struct View { package:String }
struct Sources { views:BTreeMap<String,View> }
type Error=(String,String,usize);
impl Sources { fn resolve(&self,e:Error)->Error { e } }
fn name_error(code:&str,why:String,span:usize)->Error { (code.into(),why,span) }
struct Manifest(Vec<String>);
struct Scope { names:HashMap<(Kind,String),String> }
struct Unit { file:Vec<(String,usize)> }
struct Refused { errors:Vec<()> }
struct Loader {
    imports:Option<((),Vec<Scope>)>, units:Vec<Unit>, sources:Sources,
    edge_errors:Vec<Error>,refused:Refused,declaration_diagnostics:Vec<()>,
}
mod native {
    pub(super) fn roster(m:&super::Manifest)->Result<Vec<String>,()> { Ok(m.0.clone()) }
}
mod contract_lower {
    pub fn module_tags(file:&[(String,usize)])->Vec<(String,usize)> { file.to_vec() }
}
mod source {
    use super::*;
    impl Loader {
        METHODS
    }
fn put(out:&mut Vec<u8>,s:&str) {
    out.extend((s.len() as u32).to_le_bytes());
    out.extend(s.as_bytes());
}
pub fn run() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut random=Random(0xf16a_7b39_42cd_7a98);
    let mut out=vec![0;4096];
    let mut seen=0;
    for i in 0..count {
        let a=random.text(i);
        let b="gen".to_owned()+&a;
        let mut names=HashMap::new();
        if i%2!=0 { names.insert((Kind::Component,a.clone()),b.clone()); }
        if i%5==1 { names.insert((Kind::Component,b.clone()),b.clone()); }
        let mut views=BTreeMap::new();
        views.insert(b.clone(),View{package:if i%3==0 {"remote"}else{"local/pkg"}.into()});
        if i%7==1 { views.insert(a.clone(),View{package:"other".into()}); }
        let legacy=Manifest(if i%4==3 {vec![a.clone()]}else{vec![]});
        let mut loader=Loader{
            imports:Some(((),vec![Scope{names}])),units:vec![Unit{file:vec![(a.clone(),0),(b.clone(),1),(a.clone(),2)]}],
            sources:Sources{views},edge_errors:vec![],
            refused:Refused{errors:vec![();i%2]},declaration_diagnostics:vec![();i%3]
        };
        let mut packet=Wire(Vec::new());
        packet.frame(8,|w|{
            w.frame(7,|w| for (name,view) in &loader.sources.views {
                w.frame(8,|w| {w.string(name);w.string(&view.package)});
            });
            w.frame(6,|w| for tag in &legacy.0 {w.string(tag)});
            w.frame(6,|w| for (unit,scope) in loader.units.iter().zip(&loader.imports.as_ref().unwrap().1) {
                w.frame(8,|w| {
                    let mut ordered:Vec<_>=scope.names.iter().collect();
                    ordered.sort_by_key(|((_,name),_)| name);
                    w.frame(7,|w| for ((_,name),bound) in ordered {
                        w.frame(8,|w| {w.string(name);w.string(bound)});
                    });
                    w.frame(6,|w| for (tag,_) in &unit.file {w.string(tag)});
                });
            });
        });
        loader.check_local_tags(&legacy);
        let mut expected=Vec::new();
        for (code,why,span) in &loader.edge_errors {
            expected.extend((*span as u32).to_le_bytes());
            put(&mut expected,code);
            put(&mut expected,why);
        }
        let args=[loader.edge_errors.len()as u64,loader.refused.errors.len()as u64,loader.declaration_diagnostics.len()as u64];
        assert_eq!(cli_k::cli_targets_complete(args[0],args[1],args[2]).unwrap(),loader.complete(),"{i} {args:?}");
        if expected.len()>out.len(){out.resize(expected.len(),0);}
        let needs=cli_k::cli_targets_needs_tags(&packet.0).unwrap();
        assert_eq!(needs,i%3!=0,"{i} {:?}",packet.0);
        let n=cli_k::cli_targets_tags(&packet.0,&mut out).unwrap();
        assert_eq!(n,expected.len() as i64,"{i} {:?}",packet.0);
        assert_eq!(&out[..n as usize],expected,"{i} {:?}",packet.0);
        let component=[i as u8,random.next() as u8];
        let n=cli_k::cli_targets_component(&component,&mut out).unwrap();
        assert_eq!(&out[..n as usize],hex(&component).as_bytes(),"{component:?}");
        if i<32 {
            vector("tags",&packet.0,&[],&expected);
            vector("needs_tags",&packet.0,&[],&[needs.into()]);
            vector("complete",&args.map(|v|v as u8),&[],&[loader.complete().into()]);
            vector("component",&component,&[],hex(&component).as_bytes());
        }
        seen+=1;
    }
    println!("passed {seen}");
}
}
fn main() { source::run() }
