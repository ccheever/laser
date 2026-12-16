"""Prove that the old missing inputs and a compiler change invalidate a sample."""
import os
from pathlib import Path
import shutil
import tempfile
from audit import inputs, stamp

def cache_test(work):
    root=Path.cwd()
    baseline=stamp(inputs())
    checked=[]
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        tree=Path(tmp)
        for name in ('oracle','vendor','generated','repro'):
            shutil.copytree(root/name,tree/name)
        for path in root.glob('*.lsrk'):
            shutil.copyfile(path,tree/path.name)
        pin=os.environ['K_PIN']
        try:
            os.chdir(tree)
            assert stamp(inputs())==baseline
            for name in ['oracle/payload.lsrk','oracle/overlay_paths.lsrk','oracle/change.lsrk',
                         'vendor/shared/source_index.lsrk','vendor/forma/edit/roles.lsrk',
                         'vendor/sources/shift.lsrk','oracle/mutant.py','oracle/vectors.jsonl']:
                p=Path(name)
                original=p.read_bytes()
                p.write_bytes(original+b' ' if not name.endswith('.jsonl') else b' '+original)
                assert stamp(inputs())!=baseline,name
                p.write_bytes(original)
                checked.append(name)
            os.environ['K_PIN']=pin+'-different'
            assert stamp(inputs())!=baseline
            checked.append('compiler_pin')
        finally:
            os.environ['K_PIN']=pin
            os.chdir(root)
    return checked
