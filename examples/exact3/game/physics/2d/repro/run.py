"""Run from the planar crate root. Join unedited declarations by name."""
from pathlib import Path
import os,re,subprocess

out=Path(os.environ.get('P2_SCRATCH',os.environ['CARGO_TARGET_DIR']))/'repro'
out.mkdir(exist_ok=True,parents=True)
laser=os.environ['LASER']
for key,modules in [('world',['core/world/world','core/world/staged']),
                    ('fixed',['core/world/world','core/world/staged','core/world/columns','core/world/fixed_rows']),
                    ('resources',['core/world/resources']),('terrain',['physics/sources/terrain'])]:
    body=Path(f'repro/{key}.lsrk').read_text()
    source='\n'.join(Path('vendor/game/'+p+'.lsrk').read_text() for p in modules)
    if key=='fixed':
        # The fixed-column code uses the sentinel from the frozen store types
        # at the same publication as oracle/game-source.json.
        source+='\n'+Path('repro/vendor/game/store/types.lsrk').read_text()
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
selected=out/'selected.lsrk'
selected.write_bytes(Path('repro/selected.lsrk').read_bytes())
subprocess.run([laser,'test',selected.name],cwd=out,check=True)
for name,code,message in [
    ('shape','LSR1001','second-class view type'),
    ('visitor','LSR0105','function parameters require a private function'),
    ('arena_words','LSR0107','unknown Arena method `as_slice`'),
]:
    result=subprocess.run([laser,'check',f'repro/{name}.lsrk'],text=True,capture_output=True)
    output=result.stdout+result.stderr
    print(output)
    if not result.returncode or not any(code in line and message in line for line in output.splitlines()):
        raise SystemExit('Revisit the limitation in '+name)
