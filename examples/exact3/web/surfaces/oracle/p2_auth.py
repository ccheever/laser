"""Exercise the P2 auth case with the active group's public K emitter."""
import json, os, re, subprocess as sp, sys, tempfile
from pathlib import Path

def check(out=None):
    root=Path(os.environ['RUST_TREE']).resolve()
    if out is None: out=Path(os.environ['TMPDIR']).resolve()
    with tempfile.TemporaryDirectory(prefix='p2-auth-',dir=out) as folder:
        work=Path(folder)
        # Use the providers in active/oracle/joint.py and the lead's join.
        assemble="""import sys
from pathlib import Path
sys.path.insert(0,'oracle')
import join
join.assemble(['draw','timers','events','controls','hooks','bindings','active'],Path(sys.argv[1]),{})
"""
        sp.run([sys.executable,'-B','-c',assemble,work],cwd='..',check=True)
        build=[os.environ['LASER'],'build',work/'webjoined.lsrk','--lean','--release','--json',
               '--static-lib',work/'libwebjoined.a','--emit-abi',work/'abi']
        result=json.loads(sp.check_output(build))
        assert result['ok']
        (work/'emit.rs').write_text('''
mod active { include!("abi/webjoined.rs"); }
fn main() {
    let mut bytes = vec![0; 65536];
    let n = active::web_active_account_script(0, 0, &mut bytes, &mut vec![0; 65536]).unwrap();
    std::fs::write("web/src/auth.js", &bytes[..usize::try_from(n).unwrap()]).unwrap();
}
''')
        sp.run(['rustc','--edition=2021','-O','-Adead_code','emit.rs','-L','.','-lstatic=webjoined'],cwd=work,check=True)
        script=work/'web/src/auth.js'
        script.parent.mkdir(parents=True)
        # Compile the complete case and its helper verbatim. Run it in an
        # empty fixture, first without its input, then with only K's output.
        src=(root/'web/tests/llp1184_web_p2.rs').read_text()
        helper=src[src.index('fn run_bun('):src.index('fn run_node_esm(')]
        start=src.index('#[test]\nfn p2_auth_js_')
        case=src[start:src.index('#[test]',start+1)]
        (work/'p2.rs').write_text('use std::{path::Path,process::Command};\n'+helper+case)
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(work/'web'))
        sp.run(['rustc','--edition=2021','--test','p2.rs'],cwd=work,check=True,env=env)
        skip=sp.run([work/'p2'],cwd=work,text=True,capture_output=True)
        assert skip.returncode and 'auth.js' in skip.stdout,skip
        sp.run([work/'emit'],cwd=work,check=True)
        assert script.read_bytes()==(root/'web/src/auth.js').read_bytes()
        log=sp.check_output([work/'p2'],cwd=work,text=True)
        print(log)
        passed=re.findall(r'^test (p2_auth_js_\S+) \.\.\. ok$',log,re.M)
        assert passed==[case.split('fn ')[1].split('(')[0]]
        evidence=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
                      rustc=sp.check_output(['rustc','--version'],text=True).strip(),
                      command='./check.sh p2-auth',provider='web_active_account_script(0, 0)',
                      bytes=script.stat().st_size,passed=passed,absent_script_exit=skip.returncode,
                      approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'])
        (out/'active-auth.js').write_bytes(script.read_bytes())
        (out/'p2-auth.json').write_text(json.dumps(evidence,indent=2)+'\n')
        return evidence
