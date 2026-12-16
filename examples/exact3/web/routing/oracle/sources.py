from pathlib import Path
import shutil

def stage(w,stage):
    shutil.copy('../types.lsrk',w)
    snapshots=sorted(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    stage['base']={}
    for f in sorted(Path('vendor/base').rglob('*.lsrk')):
        matches=[s.name for s in snapshots if (s/f.name).exists() and (s/f.name).read_bytes()==f.read_bytes()]
        print(f,'matches',matches,flush=True)
        assert snapshots[-1].name in matches, f
        stage['base'][f.name]=matches[-1]
        shutil.copy(f,w)
    shutil.copy(Path('..')/'shared/plan_view.lsrk',w)
    shutil.copy('vendor/route/routing_route.lsrk',w)
    imports, lines = [], [Path('../history/route_moves.lsrk').read_text()]
    for name in sorted(Path('.').glob('*.lsrk')):
        for line in name.read_text().splitlines():
            (imports if line.startswith('from ') else lines).append(line)
    groups={}
    for line in imports:
        module,names=line.split(' import ')
        groups.setdefault(module,[]).extend(names.split(', '))
    imports=[module+' import '+', '.join(names) for module,names in groups.items()]
    k = w/'webrouting.lsrk'
    k.write_text('\n'.join(imports+lines)+'\n')
    return k
