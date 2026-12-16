"""Feed the same seeded inputs to the pinned implementations and K."""
from pathlib import Path
import json
import os
import subprocess
import sys


def check_registered(root):
    work=Path.cwd()
    here=root/'oracle'
    providers=root.parent/'oracle/base'
    source=work/'registered'
    source.mkdir(exist_ok=True)
    for fixture in ['resourceinfo','recording','parsed']:
        subprocess.run([sys.executable,providers/(fixture+'_fixture.py')],cwd=source,check=True)
    scope=(providers/'recording.rs').read_text()
    (source/'scope.rs').write_text(scope[scope.index('use exact_game_core'):scope.index('fn report(')])
    for name in ['registered.rs','save_reader.rs']:
        (source/name).write_bytes((here/name).read_bytes())
    game=Path(os.environ['RUST_TREE'])/'game'
    libs=[Path(f) for line in Path('cargo.log').read_text().splitlines() if line.startswith('{')
          for f in json.loads(line).get('filenames',[])]
    core=next(p for p in libs if p.name=='libexact_game_core.rlib')
    binary=source/'compare'
    args=['rustc','--edition=2021','-O','-C','debug-assertions=yes','-C','overflow-checks=yes','--extern',f'exact_game_core={core}']
    args.extend('-Ldependency='+str(p) for p in {p.parent for p in libs})
    args.extend(['-Lnative='+str(work),'-lstatic=schema',source/'registered.rs','-o',binary])
    subprocess.run(args,cwd=game,env=dict(os.environ,SCHEMA_ABI=str(work/'abi/schema.rs'),
                   CARGO_PKG_NAME='exact-game-core'),check=True)
    for fault in ('skip-row','skip-identity','alter-row','alter-identity'):
        t=subprocess.run([binary,fault],capture_output=True,text=True)
        (source/(fault+'.log')).write_text(t.stderr)
        assert t.returncode and 'assertion' in t.stderr and 'input (0,' in t.stderr,t.stderr
    text=subprocess.check_output([binary],text=True)
    (source/'counts.log').write_text(text)
    result={}
    labels={'resources':['ok','end','invalid'],'observations':['other','appended','wake'],
            'sections':['found','absent','refused'],'identities':['ok','end','trailing']}
    lines=text.splitlines()
    assert len(lines)==len(labels)
    for (name,fields),line in zip(labels.items(),lines):
        counts=json.loads(line)
        assert len(counts)==3 and min(counts)>0 and sum(counts)==1_000_000
        result[name]=dict(zip(fields,counts))
    return result


if __name__=='__main__':
    print(check_registered(Path(os.environ['SCHEMA_DIR'])))
