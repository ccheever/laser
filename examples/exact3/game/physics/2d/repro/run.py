"""Run from the planar crate root. Join unedited declarations by name."""
from pathlib import Path
import os,re,subprocess

out=Path(os.environ.get('P2_SCRATCH',os.environ['CARGO_TARGET_DIR']))/'repro'
out.mkdir(exist_ok=True,parents=True)
laser=os.environ['LASER']
for key,modules in [('world',['core/world/world','core/world/staged']),
                    ('resources',['core/world/resources']),('terrain',['physics/sources/terrain'])]:
    body=Path(f'repro/{key}.lsrk').read_text()
    source='\n'.join(Path('vendor/game/'+p+'.lsrk').read_text() for p in modules)
    decl={m[1]:m[0] for m in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const) (\w+).*\n(?:\t.*\n)*',source)}
    needed=set()
    pending=[body]
    while pending:
        for name in re.findall(r'\b\w+\b',pending.pop()):
            if name in decl and name not in needed:
                pending.append(decl[name])
                needed.add(name)
    path=out/f'{key}.lsrk'
    path.write_text('\n'.join(d for name,d in decl.items() if name in needed)+'\n'+body)
    subprocess.run([laser,'test',path.name],cwd=out,check=True)
for name,code in [('shape','LSR1001'),('visitor','LSR0005')]:
    result=subprocess.run([laser,'check',f'repro/{name}.lsrk'],text=True,capture_output=True)
    print(result.stdout+result.stderr)
    if not result.returncode or code not in result.stdout+result.stderr:raise SystemExit('Revisit the earlier limitation in '+name)
