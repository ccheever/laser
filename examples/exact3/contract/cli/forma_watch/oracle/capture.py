"""Supplemental fixture replay. The original Cargo tests always run first."""
from pathlib import Path
import json, re, os
import integration as lane

def cut(s, left, right):
    a=s.index(left)
    return s[a:s.index(right,a+len(left))]

def item(src,decl):
    return cut(src,decl,"\n}")+"\n}\n"

def testfile(name):
    return (lane.rust/'contract/cli/tests/it'/('forma_'+name+'.rs')).read_text()

def build():
    s=testfile('retention_reuse')
    app=item(testfile('serve'),'pub(crate) fn app(')
    pkg=cut(testfile('package_params'),'pub(crate) const CARD','fn params(')
    walk=lane.original('walk')
    key=item(walk,'pub(super) fn retention_key(')
    digest=item(lane.original('serve'),'pub fn digest(')
    # Use the complete setup, matrix and writes from the private Rust case.
    # Leave the actual builds and comparisons in the unmodified test binary.
    matrix=cut(s,'    let case = |m: &str|','        let first = contract::retention_build(')
    write=cut(s,'        std::fs::write(dir.join("app.forma"), &after).unwrap();\n        let second = contract::retention_build(', '        assert!(second.reused')
    write=write.split('        let second =')[0]
    base='\n'.join([app,pkg,item(s,'fn with('),*(re.search(r'^const '+n+r': .*$',s,re.M)[0] for n in ('PIN','ICONS'))])
    preamble='''use std::path::{Path,PathBuf};
use sha2::{Digest,Sha256};
#[link(name="watch",kind="static")] extern "C" {}
mod fw { include!(concat!(env!("WATCH_LIB"),"/abi/watch.rs")); }
mod original {
    use super::digest;
''' +key+'''}
mod port {
    use super::fw;
''' +lane.retention_port(key)+'''}
''' +digest+base+(lane.base/'capture.rs').read_text()
    replay='''
#[test]
fn the_retention_build_says_what_the_whole_build_does(){
''' +matrix+'''
        observe(&dir,tag,"before");
''' +write+'''
        observe(&dir,tag,"after");
        let _=std::fs::remove_dir_all(dir);
    }
}
'''
    return preamble+replay+limits()

def limits():
    src=testfile('limits')
    names=['a_profile_colour_past_the_bound_is_refused_by_the_build_too',
           'many_profile_colours_are_taken_in_moments',
           'the_builds_scheme_and_retention_walks_are_linear',
           'the_build_refuses_past_the_axes_and_when_caps']
    items=[]
    for name in names:
        # These extra copies only harvest. No timing assertion in the
        # Cargo control or adapter is changed or run under instrumentation.
        body=item(src,'fn '+name+'()')
        spans=[]
        start=0
        writes=list(re.finditer(r'std::fs::write\([\s\S]*?\.unwrap\(\);',body))
        for i,m in enumerate(writes):
            bit=body[start:m.end()]
            if i: bit=bit[bit.index('    let mut src ='):]
            spans.append(bit+'\n    observe(&dir,"'+name+'","design'+str(i)+'");\n')
            start=m.end()
        assert spans
        items.append('#[test]\n'+''.join(spans)+'    let _=std::fs::remove_dir_all(dir);\n}\n')
    return '\n'.join(items)

def run():
    p=lane.cli/'tests/fw_watch_capture.rs'
    assert not (lane.rust/'contract/cli/tests/fw_watch_capture.rs').exists()
    p.write_text(build())
    try:
        result=lane.suite('input-replay',['-p','contract','--test','fw_watch_capture','--','--nocapture'],lane.tree)
    finally:
        p.unlink(missing_ok=True)
    assert result['exit']==0
    log=(lane.work/'input-replay.log').read_text()
    rows=[json.loads(x) for x in re.findall(r'WATCH_INPUT (\{[^\n]+\})',log)]
    assert len(rows)>0
    ids={(r['case'],r['state']) for r in rows}
    assert len(ids)==len(rows)
    assert all((k,state) in ids for k,role in ids if role in ('before','after') for state in ('before','after'))
    result["observations"]=sorted(rows,key=lambda r:(r["case"],r["state"]))
    (lane.work/'input-replay.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__':
    os.environ['CARGO_PROFILE_TEST_OPT_LEVEL']='1'
    run()
