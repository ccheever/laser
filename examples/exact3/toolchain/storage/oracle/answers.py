"""Require the same native assertions to catch omission and answer replacement."""
from pathlib import Path
import hashlib
import os
import re
import shutil
import subprocess
import tempfile

def controls(work):
    src = Path(__file__).with_suffix('.rs')
    expected = set(re.findall(r'assert_eq!\((xtc_\w+)\(',src.read_text()))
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
                '{ return Ok(!out_ret) }\n    Ok(out_ret)\n}')
    code = re.sub(r'(?ms)^(pub fn (xtc_\w+)\([^\n]*\) -> Result<\w+, LaserError> \{)(.*?\n)    Ok\(out_ret\)\n}',inject,bindings)
    assert found==expected and found
    cmd = ['rustc','--edition=2021','answers.rs','-L','..','-l','static=storage','-o','answers']
    refused = []
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        shutil.copyfile(src,Path(tmp)/'answers.rs')
        (Path(tmp)/'xtc.rs').write_text(code)
        subprocess.run(cmd,cwd=tmp,check=True)
        subprocess.run(['./answers'],cwd=tmp,env=dict(os.environ,FAULT=''),check=True)
        for name in sorted(found):
            for mode in ('skip','replace'):
                fault = mode+' '+name
                r = subprocess.run(['./answers'],cwd=tmp,env=dict(os.environ,FAULT=fault),
                                   capture_output=True,text=True)
                assert r.returncode==101 and 'assertion' in r.stderr and name in r.stderr,(fault,r.stderr)
                refused.append(fault)
    return dict(command=' '.join(cmd),entries=len(found),refused=refused,
                sha256=hashlib.sha256(src.read_bytes()).hexdigest())

if __name__=='__main__':
    print(controls(Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage'))
