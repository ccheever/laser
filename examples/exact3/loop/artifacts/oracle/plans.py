"""Replay private Plan expressions from the pinned Rust source in the real crate."""
import json, struct
from pathlib import Path

def driver(tree):
    s=(tree/'loop/src/hourly/artifacts.rs').read_text()
    def fragment(start,end):
        i=s.index(start)
        return s[i:s.index(end,i)]
    args=fragment('        command\n            .arg(if cargo.run','        let output = PhaseError::output(program(command, deadline)?')
    docs=fragment('            docs.envs(&cargo.env)', '            let docs = PhaseError::output(program(docs, deadline)?')
    select=fragment('        let selected = |p:', '        let packages: Vec<_>')
    return '''
#[test]
fn plan_vectors() {
    let mut output=std::fs::File::create(std::env::var_os("PLAN_VECTORS").unwrap()).unwrap();
    for line in ["cargo test --workspace filter", "cargo test -p leaf -- --skip x",
        "cargo run --bin hé -- arg", "cargo test --no-run", "cargo clippy -- -Dwarnings",
        "cargo test --manifest-path a", "cargo build --all", "cargo test --doc -- x",
        "cargo test --lib", "cargo test --tests filter", "env A=x cargo test foo -- --exact"] {
        let cargo=parse(line).unwrap();
        let mut command=Command::new("cargo");
''' +args+ '''
        let mut docs=Command::new("cargo");
''' +docs+ '''
        let workspace=cargo.manifest.is_some();
        let eligible=!cargo.run && !cargo.build_only && !has_target_selector(&cargo.words);
        for (doc,cmd) in [(false,&command),(true,&docs)] {
            if doc && !eligible {continue}
            let argv=cmd.get_args().map(|w|w.to_str().unwrap()).collect::<Vec<_>>();
            writeln!(output,"{}",serde_json::json!(["plan",line,workspace,doc,eligible,argv])).unwrap();
        }
    }
    for (name,named,excluded,member) in [
        ("leaf",vec!["le?*@1"],vec![],false), ("leaf",vec![],vec![],true),
        ("leaf",vec![],vec![],false),("leaf",vec!["*"],vec!["leaf"],true),
        ("leaf",vec!["#id"],vec![],false),("x🦀ab",vec!["?*a?"],vec![],false),
        ("x🦀ab",vec!["x?ab"],vec![],false),("xaaab",vec!["*ab"],vec![],false),
        ("abc",vec!["*bb"],vec![],true),("a\\nb",vec!["a?b","a*b"],vec![],true),
        ("ab",vec!["ab*"],vec![],false),("ab",vec!["a??"],vec![],false),
        ("a-b",vec!["a.b","a-[b]"],vec![],true), ("",vec!["*"],vec![],false)] {
        let defaults="workspace_default_members";
        let ids:Vec<&str>=if member {vec!["#id"]} else {vec![]};
        let metadata=serde_json::json!({"workspace_default_members":ids});
        let p=serde_json::json!({"name":name,"id":"#id"});
''' +select+ '''
        writeln!(output,"{}",serde_json::json!(["package",name,named,excluded,member,selected(&p)])).unwrap();
    }
}
'''

def replay(work,module,run,laser,lit):
    def framed(words):
        return lit(''.join(struct.pack('<I',len(w.encode())).decode()+w for w in words))
    cases=module.read_text()
    rows=Path('oracle/plans.jsonl').read_text().splitlines()
    for i,row in enumerate(rows):
        op,s,x,y,z,r=json.loads(row)
        cases+=f'\nfn test_lo_artifacts_{op}_{i}() -> bool:\n'
        if op=='package':
            cases+=f'\treturn lo_artifacts_package(name: {lit(s)},id: b"#id",named: {framed(x)},excluded: {framed(y)},member: {str(z).lower()})=={int(r)}\n'
        else:
            n=sum(4+len(w.encode()) for w in r)
            cases+=f"""	var data: FixedArray[u8,256]=fixed_new()
	var rows: FixedArray[u64,256]=fixed_new()
	var dst: FixedArray[u8,{n}]=fixed_new()
	let answer=lo_artifacts_plan(line: {lit(s)},workspace: {str(x).lower()},target: true,docs: {str(y).lower()},edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice(),edit dst: dst.as_mut_slice())
	return as_u32(answer)=={n} and ((answer>>32)&8)=={8*int(z)} and dst.as_slice().eq_at(0,{framed(r)})
"""
    (work/'plans.lsrk').write_text(cases)
    p=json.loads(run([laser,'test','plans.lsrk','--json']))
    assert p['ok'] and len(p['arms'])==3 and p['passed']==len(rows) and p['entry_errors']==0
    assert [e['status'] for e in p['entries']]==['complete']
    return len(rows)
