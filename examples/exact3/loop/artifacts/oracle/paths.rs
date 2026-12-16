// Private Rust test helpers and the three original case bodies are
// included verbatim by generate.py. Record the arguments of fixed.
use super::art_abi::lo_artifacts_paths;
use std::io::Write;
// MATCHERS
mod reference {
    use super::writes_fixture_paths;
// FIXED
    pub(super) fn oracle(source:&str,p:&regex::Regex)->Vec<String>{fixed(source,p)}
}
fn compare(source:&str,p:&regex::Regex,record:bool)->Vec<String>{
    let expected=reference::oracle(source,p);
    let code=source.lines()
        .filter(|l|!l.trim_start().starts_with("//") && !l.trim_start().starts_with("# "))
        .collect::<Vec<_>>().join("\n");
    let mut hits=vec![];
    for m in p.find_iter(&code) {
        let start=code[..m.start()].rfind('\n').map_or(0,|i|i+1);
        let line=&code[start..];
        let fixture=line.trim_start().starts_with("for (const ") && writes_fixture_paths(line);
        hits.extend([(m.start() as u64)<<32|m.len() as u64,fixture as u64]);
    }
    let mut kept=vec![0;hits.len()/2];
    let n=lo_artifacts_paths(code.as_bytes(),&hits,&mut kept).unwrap();
    assert_eq!(n as usize,expected.len(),"{source:?}");
    let result=kept[..n as usize].iter().map(|&v|code[(v>>32) as usize..][..v as u32 as usize].to_string()).collect::<Vec<_>>();
    assert_eq!(result,expected,"{source:?}");
    if record {
        let path=std::path::PathBuf::from(std::env::var_os("ART_DIR").unwrap()).join("paths.jsonl");
        let mut f=std::fs::OpenOptions::new().append(true).open(path).unwrap();
        writeln!(f,"{}",serde_json::json!([code,hits,expected])).unwrap();
    }
    result
}
fn fixed(source:&str,p:&regex::Regex)->Vec<String>{compare(source,p,true)}
// CASES
pub(super) fn examples(){
    std::fs::File::create(std::path::PathBuf::from(std::env::var_os("ART_DIR").unwrap()).join("paths.jsonl")).unwrap();
    a_published_document_and_a_mode_label_are_no_build_products();
    writing_fixture_names_does_not_open_build_products();
    fixed_tool_audit_accepts_cargo_artifact_paths();
}
pub(super) fn generated(p:&regex::Regex,seed:u32){
    let verb=["open","spawn","Command","join","exec","resolve","read","label","target",""][seed as usize%10];
    let ext=[".html",".rs","","-out"][(seed>>5) as usize%4];
    compare(&format!("// target/debug/ignored\n{verb}('release/t{seed}{ext}');\n{verb}('target/debug/z{seed}');"),p,false);
}
pub(super) fn compiled()->regex::Regex{pattern()}
pub(super) fn reference_answer(s:&str)->usize{reference::oracle(s,&pattern()).len()}
