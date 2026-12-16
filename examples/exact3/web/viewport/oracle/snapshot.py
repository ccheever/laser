"""Refresh the private dependency closure or check it byte for byte."""
import hashlib,json,subprocess,sys
from pathlib import Path

manifest=Path('vendor/inputs.json')

def upstream(name):
    # The two order files select only the declarations used by this harness.
    if name.endswith('/order'): return None
    for root,source in [('vendor/analysis/','../../plan/analysis/'),
                        ('vendor/eval/','../../engine/core-eval/'),
                        ('oracle/vendor/web/shapes/bridge.rs','../shapes/oracle/adapter/bridge.rs'),
                        ('oracle/vendor/web/','../')]:
        if name.startswith(root): return Path(source+name[len(root):]).read_bytes()
    if name=='oracle/vendor/plan/kernel.rs':
        s=Path('../../plan/analysis/oracle/adapter/lib.rs').read_text()
        prefix=s[s.index('type Kernel'):s.index('// The ABI returns')]
        return (prefix.replace('        CALLS.set(CALLS.get().wrapping_add(1));\n','')+
                s[s.index('fn read_word'):s.index('pub mod canvas_performance;')]).encode()
    raise ValueError(name)

def snapshot(refresh=False):
    data=json.loads(manifest.read_text())
    for name,expected in data['sha256'].items():
        p=Path(name)
        latest=upstream(name)
        if latest is not None:
            if refresh: p.write_bytes(latest)
            assert p.read_bytes()==latest, f'stale dependency {name}'
        digest=hashlib.sha256(p.read_bytes()).hexdigest()
        if refresh: data['sha256'][name]=digest
        else: assert digest==expected,name
    if refresh:
        data.pop('audit_integration',None)
        data['integration']=subprocess.check_output(['git','rev-parse','origin/port/exact3'],text=True).strip()
        manifest.write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    print(len(snapshot(sys.argv[1:]==['refresh'])['sha256']),'dependency files')
