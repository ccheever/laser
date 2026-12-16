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
    ref=Path('oracle/reference.rs').read_text().replace('// ARGV',pieces['ARGV'])
    ref=ref.replace('// PACKAGE',block('        let selected = |p:', '        let packages: Vec<_>'))
    for key,value in pieces.items():
        assert body.count('// '+key+'\n')==1,key
        body=body.replace('// '+key+'\n',value)
    raw=(tree/'loop/src/tool_paths_tests.rs').read_text()
    paths=Path('oracle/paths.rs').read_text()
    paths=paths.replace('// MATCHERS',raw[raw.index('fn pattern()'):raw.index('fn fixed(')])
    paths=paths.replace('// FIXED',raw[raw.index('fn fixed('):raw.index('#[test]')])
    cases=''.join(raw[raw.index('fn '+name+'('):raw.index('\n}',raw.index('fn '+name+'('))+2]+'\n' for name in [
        'a_published_document_and_a_mode_label_are_no_build_products','writing_fixture_names_does_not_open_build_products','fixed_tool_audit_accepts_cargo_artifact_paths'])
    helpers=raw[:raw.index('fn fixed(')]+raw[raw.index('fn inventory('):raw.index('#[test]',raw.index('fn inventory('))]
    helpers+=raw[raw.index('fn excess_hits('):raw.index('#[test]',raw.index('fn excess_hits('))]
    fixtures=raw[raw.index('fn tool_path_audit_refuses_every'):].replace('#[test]','')
    reads=raw[raw.index('    let root = root.canonicalize()',raw.index('pub(crate) fn audit')):raw.index('        known.insert(')]
    reads=reads.replace('let mut known = BTreeMap::new();','')
    paths+=Path('oracle/inventory.rs').read_text().replace('// HELPERS',helpers).replace('// FIXTURES',fixtures).replace('// READS',reads)
    ws=(tree/'loop/src/hourly/artifacts/workspaces.rs').read_text()
    candidates=ws[ws.index('    let candidates: Vec<_>'):ws.index('    if names.is_empty()')]
    resolution=ws[ws.index('    let workspace = |cargo:'):ws.index('    Ok(())',ws.index('    let workspace = |cargo:'))]
    catalog=Path('oracle/catalog.rs').read_text().replace('// CANDIDATES',candidates).replace('// RESOLUTION',resolution)
    guard=block('pub(super) struct Guard {','impl Guard {').replace('tempfile::TempDir','Directory')
    env=block('    fn environment(&self, command:', '    pub fn directory(&self)')
    env=env.replace('command: &mut Command)', 'command: &mut Command,groups:bool,private:bool)').replace(
        'std::env::var_os(crate::process::HOURLY_CHILD_GROUPS).is_none()', '!groups').replace(
        'std::env::var_os("EXACT_HOURLY_PRIVATE_TARGET").is_some()', 'private')
    projection=Path('oracle/adapter/environment.rs').read_text().split('    fn environment(')[0]
    fixture=Path('oracle/environment.rs').read_text().replace('// GUARD',guard).replace('// ENVIRONMENT',env).replace('// INPUTS',projection)
    body+='\nmod environment {\n'+fixture+'\n}\n'+'fn artifact_frame'+Path('oracle/adapter/plan.rs').read_text().split('fn artifact_frame')[1]
    return body+'\n'+ref+'\nmod catalog {\n'+catalog+'\n}\n'+'\nmod paths {\n'+paths.replace('// CASES',cases)+'\n}\n'

def compare(tree,work,overlay,cargo,run,n,record=False,inventory=False):
    root=overlay()
    src=root/'loop/src/hourly'
    shutil.copyfile(work/'abi/artifacts.rs',src/'art_abi.rs')
    with (src/'artifacts.rs').open('a') as f:
        f.write('\n#[path="art_abi.rs"] mod art_abi;\n#[path="generated.rs"] mod generated;\n')
    (src/'generated.rs').write_text(driver(tree))
    build=root/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','fn main() {\n    println!("cargo:rustc-link-search=native='+str(work)+'");\n    println!("cargo:rustc-link-lib=static=art");'))
    result=run(cargo+['artifact_generated','--','--nocapture'],root,ART_N=str(n),ART_DIR=str(work),ART_INVENTORY=str(work/'indexed') if inventory else '')
    assert '1 passed' in result,result[-500:]
    report=json.loads((work/'generated.json').read_text())
    assert report['calls'] and all(v>=n for v in report['calls'].values()),report
    if record: shutil.copyfile(work/'products.jsonl','oracle/products.jsonl')
    assert (work/'products.jsonl').read_bytes()==Path('oracle/products.jsonl').read_bytes()
    if record: shutil.copyfile(work/'paths.jsonl','oracle/paths.jsonl')
    assert (work/'paths.jsonl').read_bytes()==Path('oracle/paths.jsonl').read_bytes()
    report['isolated_hits']=len((work/'paths.jsonl').read_text().splitlines())
    if record: shutil.copyfile(work/'catalog.jsonl','oracle/catalog.jsonl')
    assert (work/'catalog.jsonl').read_bytes()==Path('oracle/catalog.jsonl').read_bytes()
    report['catalog_vectors']=len((work/'catalog.jsonl').read_text().splitlines())
    if record: shutil.copyfile(work/'environment.jsonl','oracle/environment.jsonl')
    assert (work/'environment.jsonl').read_bytes()==Path('oracle/environment.jsonl').read_bytes()
    report['environment_vectors']=len((work/'environment.jsonl').read_text().splitlines())
    if inventory:
        report['audit_sources_hits']=json.loads((work/'inventory.json').read_text())
        assert len(report['audit_sources_hits'])==4
    print('Generated',report,flush=True)
    return report
