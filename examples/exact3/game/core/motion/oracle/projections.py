"""Tap the test fixture values before their stock assertions."""
import os,re,subprocess,json
from pathlib import Path
here=Path(os.environ['here'])
rust=Path(os.environ['RUST_TREE'])/'game'
s=(rust/'core/tests/track_deadline.rs').read_text().split('\n',1)[1]
names=re.findall(r'#\[test\]\nfn (\w+)\(',s)
assert len(names)==2
for old,new in zip(names,['first','second']):
    s=s.replace('#[test]\nfn '+old,'fn '+new)
for name in ['value','retargeted','timed','zero_ticks','edge']:
    where=s.index('    assert_eq!',s.index('let '+name+' ='))
    fn='pair' if name in ['value','timed'] else 'single'
    add=f'    record_{fn}("{name}",&{name});\n'
    if name=='value':
        add+='    record_pair("beyond",&Timed{alpha:track(u64::MAX,1),..value.clone()});\n'
    s=s[:where]+add+s[where:]
Path('timed.rs').write_text(s)
Path('projections.rs').write_bytes((here/'oracle/projections.rs').read_bytes())
dirs=sorted({str(Path(p).parent) for a in map(json.loads,Path('cargo.jsonl').read_text().splitlines()) for p in a.get('filenames',[])})
env=dict(os.environ,CARGO_PKG_NAME='exact-game-core')
core, = [Path(p) for a in map(json.loads,Path('cargo.jsonl').read_text().splitlines()) for p in a.get('filenames',[]) if p.endswith('/libexact_game_core.rlib')]
out=Path.cwd()
subprocess.run(['rustc','--edition','2021','--extern',f'exact_game_core={core}',*[f'-Ldependency={d}' for d in dirs],str(out/'projections.rs'),'-o',str(out/'projections')],cwd=rust,env=env,check=True)
cases=subprocess.check_output(['./projections'],text=True)
code=(here.parent/'types.lsrk').read_text()+(here/'deadlines.lsrk').read_text()
code=(here/'index.lsrk').read_text()+code+(here/'oracle/projections.lsrk').read_text()+cases
Path('projection_cases.lsrk').write_text(code)
subprocess.run([env['LASER'],'test','projection_cases.lsrk'],check=True)
