use crate::record;
use contract::{CompileError, SourceMap};
use exact_plan::Plan;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

fn diagnostics(errors: &[CompileError]) -> Vec<Value> {
    errors.iter().map(|e| {
        let related:Vec<_> = e.related.iter().map(|r|json!([r.span.line,r.span.col,r.span.end_col,r.note])).collect();
        json!([e.pass,e.id,e.message,e.span.line,e.span.col,e.span.end_col,e.span.source_id,
               e.file.as_ref().map(|p|p.file_name().unwrap().to_str().unwrap()),related])
    }).collect()
}

fn plan_result(plan: Result<&Plan, &[CompileError]>) -> Value {
    match plan {
        Ok(p) => json!([p.encode().len(), format!("{:x}", Sha256::digest(p.encode()))]),
        Err(e) => json!(diagnostics(e)),
    }
}

pub fn compile(src: &str) -> Result<Plan, CompileError> {
    let answer=contract::compile(src);
    record(json!(["compile",src,plan_result(answer.as_ref().map_err(std::slice::from_ref))]));
    if std::thread::current().name().unwrap().starts_with("function_graph::") {
        let file=contract_syntax::parse(src).unwrap();
        let mut names=String::new();
        let mut words=vec![0,u32::try_from(file.fns.len()).unwrap()];
        words.resize(2+file.fns.len()*4,0);
        for (i,f) in file.fns.iter().enumerate(){
            let start=words.len();
            for e in f.body.walk(){
                if let contract_syntax::Expr::Call(name,..)=e{
                    words.extend([1,u32::try_from(names.len()).unwrap(),u32::try_from(name.len()).unwrap(),0,0,0]);
                    names.push_str(name);
                }else{words.extend([0;6]);}
            }
            let end=words.len();
            words[2+4*i..6+4*i].copy_from_slice(&[u32::try_from(names.len()).unwrap(),u32::try_from(f.name.len()).unwrap(),u32::try_from(start).unwrap(),u32::try_from(end).unwrap()]);
            names.push_str(&f.name);
        }
        let (site,message)=match &answer {
            Ok(_) => (0,""),
            Err(e) => {
                assert_eq!(e.id,"type-fn-recursive");
                (1+file.fns.iter().position(|f| f.span==e.span).unwrap(),e.message.as_str())
            }
        };
        record(json!(["graph",words,names,site,message]));
    }
    answer
}

pub fn snapshot(src:&str)->(Result<Plan,CompileError>,Vec<CompileError>){
    let (p,w)=contract::testing::compile_snapshot(src);
    record(json!(["snapshot",src,plan_result(p.as_ref().map_err(std::slice::from_ref)),diagnostics(&w)]));
    (p,w)
}

fn files(path:&Path)->std::collections::BTreeMap<String,String>{
    std::fs::read_dir(path.parent().unwrap()).unwrap().map(|f|{
        let f=f.unwrap();
        (f.file_name().into_string().unwrap(),std::fs::read_to_string(f.path()).unwrap())
    }).collect()
}

pub fn all(path:&Path,mapped:bool)->Result<(Plan,Option<SourceMap>),Vec<CompileError>>{
    let a=contract::compile_path_all(path,mapped);
    record(json!(["all",files(path),plan_result(a.as_ref().map(|x|&x.0).map_err(|e|e.as_slice())),mapped]));
    a
}
pub fn path(path:&Path)->Result<Plan,CompileError>{
    let a=contract::compile_path(path);
    record(json!(["path",files(path),plan_result(a.as_ref().map_err(std::slice::from_ref))]));
    a
}
pub fn mapped(path:&Path)->Result<(Plan,SourceMap),CompileError>{
    let a=contract::compile_path_mapped(path);
    record(json!(["mapped",files(path),plan_result(a.as_ref().map(|x|&x.0).map_err(std::slice::from_ref))]));
    a
}
pub fn selection(path:&Path,c:contract_lower::CaptureSites)->Result<(Plan,Option<SourceMap>),CompileError>{
    let a=contract::SourceMap::compile_path_capturing(path,c);
    record(json!(["selection",files(path),plan_result(a.as_ref().map(|x|&x.0).map_err(std::slice::from_ref))]));
    a
}
pub fn table(map:&SourceMap,bytes:&[u8],base:&Path)->Vec<u8>{
    let t=map.selection_table(bytes,base).unwrap();
    let original=map.development_table(bytes,base).unwrap();
    let off=40+u32::from_le_bytes(t[36..40].try_into().unwrap()) as usize;
    record(json!(["table",bytes.len(),t.len(),format!("{:x}",Sha256::digest(&t)),t[3],off,
        if t[3]==2 {std::str::from_utf8(&t[off..t.len()-32]).unwrap()} else {""}, original,t]));
    t
}
pub fn tests(src:&str)->Result<Vec<contract_syntax::TestDecl>,CompileError>{
    let answer=contract::tests(src);
    match &answer {
        Err(e)=>record(json!(["invalid",src,diagnostics(std::slice::from_ref(e))])),
        Ok(cases)=>{
            let mut store=crate::store::Store::default();
            let root=store.list(cases);
            record(json!(["device",src,root,store.bytes,store.edges,store.rows,store.cells,contract::tests_json(cases)]));
        }
    }
    answer
}
