"""Fault the staged safe Rust interface before it dispatches to K."""
from pathlib import Path
import json,os,re,subprocess
from prepare import work,tree

def instrument(bindings):
    def fault(m):
        return m[0]+'''    if std::env::var("SPLIT_EARLY").as_deref()==Ok("'''+m[1]+'''") {
        eprintln!("SPLIT-EARLY '''+m[1]+'''");
        return Ok(0);
    }
'''
    return re.sub(r'^pub fn (web_\w+)\([^\n]+ -> Result<i(?:32|64), LaserError> \{\n',fault,bindings,flags=re.M)

def runtime_case():
    expected=Path('oracle/runtime.tsv').read_text().splitlines()[0].split('\t')[2]
    probe="""
#[test]
fn adapter_document(){
    let page=b"A<script>(()=>{f()})();</script>Z";
    let mut dst=[0;4];
    assert_eq!(split_k::web_split_document(page,1,page.len() as u32-1,b"M",b"B",&mut dst).unwrap(),4);
    assert_eq!(&dst,b"AMBZ");
}
"""
    return probe+'\n#[test]\nfn adapter_loader(){assert_eq!(runtime(None),'+json.dumps(expected)+');}\n'

def verify(calls):
    log=(work/'traced.log').read_text()
    runner=re.search(r'Running unittests [^\n]+ \((.+)\)',log)[1]
    prefix='regions::data_split::tests::'
    expected=set(re.findall(r'^pub fn (web_\w+)\(',(work/'websplit.rs').read_text(),re.M))
    expected.add('web_regions_read')
    candidates={name:[] for name in expected}
    for case,names in calls.items():
        for name in names:
            candidates[name].append(prefix+case)
    candidates['web_split_runtime']=['regions::data_split::adapter_loader']
    candidates['web_split_document']=['regions::data_split::adapter_document']
    def run(case,name):
        return subprocess.run([runner,'--exact',case,'--nocapture','--test-threads=1'],
            cwd=tree/'web',env=dict(os.environ,SPLIT_EARLY=name),text=True,
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    result={}
    with (work/'skipped.log').open('w') as output:
        for name,tests in sorted(candidates.items()):
            # First try a counterexample with a complete site or an explicit gate.
            tests.sort(key=lambda c: ('authenticated' not in c,len(c)))
            for case in tests:
                bad=run(case,name)
                output.write(bad.stdout)
                if not bad.returncode: continue
                assert 'SPLIT-EARLY '+name in bad.stdout and '1 failed' in bad.stdout,(case,name)
                good=run(case,'')
                output.write(good.stdout)
                assert good.returncode==0 and '1 passed' in good.stdout and ' '+name+'\n' in good.stdout,(case,name)
                result[name]=case
                break
            assert name in result,('No failed Rust witness for bypass',name,tests)
    return result
