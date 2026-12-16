"""Build the mutant once. Try the affected operations before all vectors."""
import os
from pathlib import Path
import subprocess
import sys

if __name__=='__main__':
    root=Path.cwd()
    wasm=root/'fast.wasm'
    if sys.argv[1]=='full':
        if not wasm.exists():
            subprocess.run([sys.executable,'-B','oracle/mutate.py'],check=True)
        else:
            subprocess.run(['node','oracle/wasm.mjs',wasm,'private'],check=True)
    else:
        from samples import operations
        selected=operations.get(Path(sys.argv[1]).stem)
        out=root/'fast'/'oracle'
        out.mkdir(parents=True,exist_ok=True)
        for table in ('vectors.tsv','refusals.tsv'):
            rows=(root/'oracle'/table).read_bytes().splitlines(keepends=True)
            data=b''.join(r for r in rows if selected is None or int(r.split(b'\t')[0]) in selected)
            (out/table).write_bytes(data)
        # The same assembly as mutate.py, including the private probes.
        shared={'types','text','fields','number','plan_view','radix','pull','json'}
        files=[Path('writer.lsrk')]+sorted(p for p in root.glob('*.lsrk')
                if p.stem not in shared and p.stem not in ('writer','fault'))
        unit=Path('fault.lsrk')
        unit.write_text('\n'.join(p.read_text() for p in files+[Path('oracle/private.lsrk')]))
        subprocess.run([os.environ['LASER'],'build',unit,'--target=wasm32','--lean','--release','-o',wasm],check=True)
        subprocess.run(['node',root/'oracle/wasm.mjs',wasm,'private'],cwd=out.parent,check=True)
