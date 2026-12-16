"""Rebuild each auditor fault and require a wasm answer mismatch."""
from pathlib import Path
import os, shutil, subprocess
from join import join
from wasm import flags

faults=[
    ('M04','resolved_use','for j in 1..<name.len:', 'for j in 2..<name.len:'),
    ('M05','resolved_use','if p[i]!=CLI_USE_NONE and cli_use_region(p:, arm: p[i])==region:', 'if false:'),
    ('M06','alias','for hop in 0..<321:', 'for hop in 0..<320:'),
    ('M07','evaluator','calls>=65536', 'calls>=65535'),
    ('M08','evaluator','var budget: u32=65536', 'var budget: u32=65535'),
    ('M12','evaluator','f.depth>=64', 'f.depth>=63'),
    ('M12-settled','evaluator','if depth>=64', 'if depth>=63'),
    ('M13','evaluator','h.read_u32_le(v+1)==1', 'h.read_u32_le(v+1)>=1'),
]

def verify(work):
    root=work/'faults'
    root.mkdir(exist_ok=True)
    original=join(root)
    for f in [*Path('oracle').glob('*.tsv'), Path('oracle/wasm.js')]:
        shutil.copy(f,root)
    refused=[]
    for name,file,before,after in [('control','','',''), *faults]:
        src=original
        if before:
            assert Path(file+'.lsrk').read_text().count(before)==1
            assert original.count(before)==1,(name,before)
            src=original.replace(before,after)
        (root/'projection.lsrk').write_text(src)
        with (root/(name+'-build.log')).open('w') as log:
            subprocess.run(flags(src),cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
        r=subprocess.run(['node','wasm.js'],cwd=root,text=True,capture_output=True)
        (root/(name+'.log')).write_text(r.stdout+r.stderr)
        if not before:
            assert r.returncode==0, r.stderr[:700]
            print('audit control',r.stdout.strip(),flush=True)
            continue
        assert r.returncode and 'AssertionError' in r.stderr,(name,r.stderr[:700])
        print('refused',name,flush=True)
        refused.append(name)
    return dict(command='python3 oracle/faults.py',refused=refused)

if __name__=='__main__':
    verify(Path(os.environ['CARGO_TARGET_DIR'])/'cli-projection')
