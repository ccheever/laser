use contract::PreflightDiagnostic as Issue;
use serde_json::{json, Value};
use std::{fs, path::Path, io::Write};

fn record(mut value: Value) {
    if let Some(src) = value["manifest"].as_str() {
        let json: Value = serde_json::from_str(src).unwrap();
        value["canonical"] = json.to_string().into();
    }
    if let Some(src)=value["source"].as_str(){ lexical(src); }
    value["case"] = std::thread::current().name().unwrap().into();
    let mut file = fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("CAPTURE").unwrap()).unwrap();
    let normalized = value.to_string().replace(&std::env::var("EXACT_ROOT").unwrap(), "$root");
    writeln!(file, "{normalized}").unwrap();
}

fn batch(rows: Vec<Issue>) {
    let mut order: Vec<_> = (0..rows.len()).collect();
    order.sort_by_key(|&i| &rows[i]);
    order.dedup_by_key(|i| &rows[*i]);
    record(json!({"rows": rows.iter().map(Issue::to_json).collect::<Vec<_>>(), "order": order}));
}

#[test]
fn seeded_order() {
    let mut seed = 12345u32;
    let mut word = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ["", "a", "aa", "b", "é", "ø", "a/b", "a-b"][(seed>>29) as usize].to_owned()
    };
    for n in 0..12 {
        let mut rows = Vec::new();
        for i in 0..n {
            let mut item = Issue {code: word(), file: word().into(), pointer: word(),
                remedy: word(), name: Some(word())};
            rows.push(duplicate(&item));
            match i % 6 {
                0 => item.name = None,
                1 => item.remedy.push('x'),
                2 => item.pointer = word(),
                3 => item.file = word().into(),
                4 => item.name = Some(word()),
                _ => (),
            }
            rows.push(item);
        }
        batch(rows);
    }
}

fn command(root: &Path, args: &[&str], output: &std::process::Output) {
    let rows: Value = serde_json::from_slice(&output.stdout).unwrap();
    let normalize = |s: &str| s.replace(root.to_str().unwrap(), "$app")
        .replace(std::env::var("EXACT_ROOT").unwrap().as_str(), "$root");
    let read = |p: &str| fs::read_to_string(root.join(p)).ok();
    record(json!({"args": args, "status": output.status.code(),
        "source": read("app.contract"), "manifest": read("app.json"),
        "reply": serde_json::from_str::<Value>(&normalize(&rows.to_string())).unwrap()}));
    if args[0] == "preflight" {
        let mut diagnostics = Vec::new();
        for row in rows.as_array().unwrap().iter().rev() {
            let field = |k: &str| normalize(row[k].as_str().unwrap());
            diagnostics.push(Issue { code: field("code"), file: field("file").into(),
                pointer: field("pointer"), remedy: field("remedy"),
                name: row["name"].as_str().map(normalize) });
        }
        if let Some(first) = diagnostics.first().map(duplicate) { diagnostics.push(first); }
        batch(diagnostics);
    }
}

fn duplicate(r: &Issue) -> Issue {
    Issue {code:r.code.clone(), file:r.file.clone(), pointer:r.pointer.clone(),
        remedy:r.remedy.clone(), name:r.name.clone()}
}

fn issues(errors: &[contract::CompileError]) -> Value {
    Value::Array(errors.iter().map(|e| json!({
        "pass": e.pass, "id": e.id, "message": e.message,
        "file": e.file.as_ref().and_then(|path|path.file_name()).and_then(|s| s.to_str()),
        "span": [e.span.source_id,e.span.line,e.span.col,e.span.end_col],
        "related": format!("{:?}",e.related),
        "rank": contract::warning_rank(e),
    })).collect())
}

fn compile_result(kind: &str, src: &str, plan: Option<&exact_plan::Plan>,
                  errors: &[contract::CompileError], warnings: &[contract::CompileError]) {
    record(json!({"kind":kind,"source":src,"errors":issues(errors),"warnings":issues(warnings),
        "plan":plan.map(|p|contract::plan_digest(&p.encode()))}));
}

pub(super) fn compile(src: &str) -> Result<exact_plan::Plan, contract::CompileError> {
    let r = contract::compile(src);
    compile_result("compile", src, r.as_ref().ok(), r.as_ref().err().map_or(&[],std::slice::from_ref), &[]);
    r
}

pub(super) fn compile_warned(src: &str) -> (Result<exact_plan::Plan, contract::CompileError>,Vec<contract::CompileError>) {
    let r = contract::compile_warned(src);
    compile_result("compile_warned",src,r.0.as_ref().ok(), r.0.as_ref().err().map_or(&[],std::slice::from_ref),&r.1);
    r
}

pub(super) fn compile_path_all_warned(path:&Path, mapped:bool) -> contract::Warned {
    let r=contract::compile_path_all_warned(path,mapped);
    compile_result("compile_path_all_warned",&fs::read_to_string(path).unwrap(),
        r.0.as_ref().ok().map(|p|&p.0),r.0.as_ref().err().map_or(&[],Vec::as_slice),&r.1);
    r
}

pub(super) fn compile_path_source_all(path:&Path,src:&str,mapped:bool)
 -> Result<(exact_plan::Plan,Option<contract::SourceMap>),Vec<contract::CompileError>> {
    let r=contract::compile_path_source_all(path,src,mapped);
    compile_result("compile_path_source_all",src,r.as_ref().ok().map(|p|&p.0),
                   r.as_ref().err().map_or(&[],Vec::as_slice),&[]);
    r
}

pub(super) fn read_diagnostics(path:&Path) -> Result<contract::Manifest, Vec<Issue>> {
    let r=contract::Manifest::read_diagnostics(path);
    let rows: Vec<_> = r.as_ref().err().into_iter().flatten().map(duplicate).collect();
    record(json!({"manifest":fs::read_to_string(path.join("app.json")).unwrap(), "accepted":r.is_ok()}));
    batch(rows);
    r
}

pub(super) fn publish_plan<'a>(path:&'a Path, plan:&'a [u8],
    items: impl IntoIterator<Item=(&'a Path,Option<&'a [u8]>)>) -> Result<(),contract::CompileError> {
    let items:Vec<_>=items.into_iter().collect();
    let r=contract::publish_plan(path,plan,items.iter().copied());
    record(json!({"publish":path.file_name().unwrap().to_str(),"plan_bytes":plan,
        "items":items.iter().map(|(p,b)|(p.file_name().unwrap().to_str(),b)).collect::<Vec<_>>(),
        "error":r.as_ref().err().map(|e|&e.id)}));
    r
}

pub(super) fn admit_saved_web_plan(plan:&exact_plan::Plan, bytes:&[u8], input:&Path, app:&Path,
    captured:Option<contract::CapturedManifest<'_>>, carried:&[(String,std::path::PathBuf)])
    -> Result<(contract::Manifest,Value,String,Option<String>),Vec<contract::CompileError>> {
    let r=contract::admit_saved_web_plan(plan,bytes,input,app,captured,carried);
    record(json!({"saved":contract::plan_digest(bytes),"carried":carried.iter().map(|(k,_)|k).collect::<Vec<_>>(),
        "manifest":fs::read_to_string(app.join("app.json")).ok(),
        "errors":r.as_ref().err().map(|v|issues(v))}));
    r
}

pub(super) fn lexical(src:&str) {
    use contract_syntax::{Lexer,TokenKind::*};
    let mut rows=Vec::new();
    let error=match Lexer::tokenize(src,1) {
        Ok(tokens)=>{
            for t in tokens {
                let tag=match t.kind {
                    Ident(_)=>0,Number(_)=>1,Unit(_,_)=>2,Str(_)=>3,Template(_)=>4,
                    Punct(_)=>5,Newline=>6,Indent=>7,Dedent=>8,Eof=>9
                };
                rows.push([tag,t.span.line,t.span.col,t.span.end_col]);
            }
            None
        }
        Err(e)=>Some(json!([e.id,e.span.line,e.span.col,e.span.end_col,e.message]))
    };
    record(json!({"lex":src,"tokens":rows,"refusal":error}));
}
