"""Compile the oracle next to the unchanged functions in a scratch crate."""
import json,re,shutil
from pathlib import Path

def driver(tree):
    s=(tree/'loop/src/hourly/artifacts.rs').read_text()
    def block(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    pieces={
        'SELECT':block('        let defaults = if cargo.words.', '        if packages.is_empty()'),
        'DOCS':block('        let has_doctests =', '        if !cargo.run && !cargo.build_only'),
        'PRODUCT':block('        let mut binaries = Env::new();','            let original = Path::new(exe);'),
        'HEADER':block('            let header = if cargo.run', '            result.runs.push('),
        'ARGV':block('        command\n            .arg(if cargo.run','        let output = PhaseError::output(program(command, deadline)?'),
    }
    body=Path('oracle/generated.rs').read_text()
    for key,value in pieces.items():
        assert body.count('// '+key+'\n')==1,key
        body=body.replace('// '+key+'\n',value)
    raw=(tree/'loop/src/tool_paths_tests.rs').read_text()
    paths=Path('oracle/paths.rs').read_text()
    paths=paths.replace('// MATCHERS',raw[raw.index('fn pattern()'):raw.index('fn fixed(')])
    paths=paths.replace('// FIXED',raw[raw.index('fn fixed('):raw.index('#[test]')])
    cases=''.join(raw[raw.index('fn '+name+'('):raw.index('\n}',raw.index('fn '+name+'('))+2]+'\n' for name in [
        'a_published_document_and_a_mode_label_are_no_build_products','writing_fixture_names_does_not_open_build_products','fixed_tool_audit_accepts_cargo_artifact_paths'])
    return body+'\nmod paths {\n'+paths.replace('// CASES',cases)+'\n}\n'

def compare(tree,work,overlay,cargo,run,n,record=False):
    root=overlay()
    src=root/'loop/src/hourly'
    shutil.copyfile(work/'abi/artifacts.rs',src/'art_abi.rs')
    with (src/'artifacts.rs').open('a') as f:
        f.write('\n#[path="art_abi.rs"] mod art_abi;\n#[path="generated.rs"] mod generated;\n')
    (src/'generated.rs').write_text(driver(tree))
    build=root/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','fn main() {\n    println!("cargo:rustc-link-search=native='+str(work)+'");\n    println!("cargo:rustc-link-lib=static=art");'))
    result=run(cargo+['artifact_generated','--','--nocapture'],root,ART_N=str(n),ART_DIR=str(work))
    assert '1 passed' in result,result[-500:]
    report=json.loads((work/'generated.json').read_text())
    assert report['calls'] and all(v>=n for v in report['calls'].values()),report
    if record: shutil.copyfile(work/'products.jsonl','oracle/products.jsonl')
    assert (work/'products.jsonl').read_bytes()==Path('oracle/products.jsonl').read_bytes()
    if record: shutil.copyfile(work/'paths.jsonl','oracle/paths.jsonl')
    assert (work/'paths.jsonl').read_bytes()==Path('oracle/paths.jsonl').read_bytes()
    report['isolated_hits']=len((work/'paths.jsonl').read_text().splitlines())
    print('Generated',report,flush=True)
    return report
