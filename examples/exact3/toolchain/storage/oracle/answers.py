"""Check result dependence even when the binding still calls K."""
from pathlib import Path
import hashlib
import os
import re
import shutil
import subprocess
import tempfile

from adapter.run import ENTRIES

def controls(work):
    src = Path(__file__).with_suffix('.rs')
    # One non-default Rust expectation for each ABI entry. Internal
    # requests have protocol answers rather than public Rust return types.
    expected = dict(re.findall(r'assert_eq!\((xtc_\w+)\(.*?\.unwrap\(\), (true|\d+), "xtc_\w+"\);',src.read_text()))
    assert ENTRIES <= expected.keys(), ENTRIES-expected.keys()
    bindings = (work/'xtc.rs').read_text()
    found = set()
    def inject(m):
        name = m[2]
        if name not in expected:
            return m[0]
        found.add(name)
        return (m[1]+'\n    if std::env::var("FAULT").as_deref()==Ok("skip '+name+'") '
                '{ return Ok(Default::default()) }'+m[3]+
                '    if std::env::var("FAULT").as_deref()==Ok("replace '+name+'") '
                '{ out_ret = !out_ret; }\n    Ok(out_ret) // '+name+'\n}')
    code = re.sub(r'(?ms)^(pub fn (xtc_\w+)\([^\n]*\) -> Result<\w+, LaserError> \{)(.*?\n)    Ok\(out_ret\)\n}',inject,bindings)
    assert found==expected.keys()
    cmd = ['rustc','--edition=2021','answers.rs','-L','..','-l','static=storage','-o','answers']
    refused = []
    bypass = []
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        shutil.copyfile(src,Path(tmp)/'answers.rs')
        def build(source):
            (Path(tmp)/'xtc.rs').write_text(source)
            subprocess.run(cmd,cwd=tmp,check=True,capture_output=True)
            subprocess.run(['./answers'],cwd=tmp,env=dict(os.environ,FAULT=''),check=True)
        def depends(mode,name):
            r = subprocess.run(['./answers'],cwd=tmp,env=dict(os.environ,FAULT=mode+' '+name),
                               capture_output=True,text=True)
            if r.returncode==0:
                return False
            assert r.returncode==101 and 'assertion' in r.stderr and name in r.stderr,(mode,name,r.stderr)
            return True
        build(code)
        for name in sorted(found):
            for mode in ('skip','replace'):
                assert depends(mode,name), (mode,name)
                refused.append(mode+' '+name)
        # Rebuild one entry at a time. The FFI call, status, output
        # writes and normal assertion all still succeed. A binding
        # returning the Rust witness masks a poisoned K result, which
        # the same dependence check must reject.
        for name in sorted(ENTRIES):
            site = 'Ok(out_ret) // '+name+'\n'
            assert code.count(site)==1
            build(code.replace(site,'Ok('+expected[name]+')\n'))
            assert not depends('replace',name),name
            bypass.append(name)
    return dict(command=' '.join(cmd),entries=len(found),refused=refused,
                adapter_entries=len(ENTRIES),masked_returns_rejected=bypass,
                sha256=hashlib.sha256(src.read_bytes()).hexdigest())

if __name__=='__main__':
    print(controls(Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage'))
