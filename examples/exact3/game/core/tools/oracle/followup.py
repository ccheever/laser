"""Reapply the exact selector survivors against independent Rust images."""
import csv
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import fixed
from vectors import raw
from filter import select

home=fixed.home
oracle=fixed.oracle
target=fixed.target
laser=fixed.laser
work=Path.cwd()/'followup'
work.mkdir(exist_ok=True)
os.chdir(work)
run=fixed.run
game=Path(os.environ['RUST_TREE'])/'game'
log=run('cargo','build','--offline','--locked','--message-format=json','-p','exact-game-core','-p','exact-game-drift',cwd=game)
dirs=sorted({Path(f).parent for line in log.splitlines() for f in json.loads(line).get('filenames',[])})
run('rustc','--edition=2021','-O','-Coverflow-checks=yes',oracle/'selector.rs','--extern',
    f'exact_game_core={target}/debug/libexact_game_core.rlib',*[f'-Ldependency={d}' for d in dirs],'-o','selector')
stock=run('./selector')
Path('selector.tsv').write_text(stock)
if sys.argv[1]=='harvest':
    sys.exit()
assert stock==(oracle/'selector.tsv').read_text()
cases=''
for i,line in enumerate(stock.splitlines()):
    a,b,tag=line.split('\t')
    cases+=f"""
pub fn test_gc_tools_diff_more_{i}() -> bool:
	var a: FixedArray[u32,12]=fixed_new()
	var b: FixedArray[u32,12]=fixed_new()
	var nodes: FixedArray[u64,24]=fixed_new()
	var x: FixedArray[u8,20]=fixed_new()
	var y: FixedArray[u8,20]=fixed_new()
	let p=gc_first_difference(a: {raw(a)}, b: {raw(b)}, edit left: a.as_mut_slice(), edit right: b.as_mut_slice(), edit nodes: nodes.as_mut_slice(), edit lbuf: x.as_mut_slice(), edit rbuf: y.as_mut_slice())
	return p.status==0 and p.section=={tag}
"""
src=select(fixed.library()+cases,'diff')
n=cases.count('pub fn test_gc_tools_')
Path('more.lsrk').write_text(src)
result=json.loads(run(laser,'test','more.lsrk','--json'))
entry,=result['entries']
assert result['ok'] and result['passed']==n and entry['status']=='complete' and entry['path']=='more.lsrk' and len(entry['tests'])==n
Path('wasm.lsrk').write_text(src.replace('pub fn test_gc_tools_', '@export_abi\npub fn test_gc_tools_'))
run(laser,'build','wasm.lsrk','--target=wasm32','--release','--lean','-o','tests.wasm')
print(run('node',oracle/'wasm.mjs',str(n)))
caught=[]
for r in csv.DictReader((home/'mutation-diff.tsv').open(),delimiter='\t'):
    if r['result']!='SURVIVED': continue
    line=(home/'diff.lsrk').read_text().splitlines()[int(r['line'])-1]
    assert line.strip()==r['source'] and line.count(r['was'])==1 and src.count(line)==1
    change=line.replace(r['was'],r['became'])
    Path('changed.lsrk').write_text(src.replace(line,change))
    cmd=[laser,'test','changed.lsrk','--json']
    fixed.commands.append('laser test changed.lsrk --json (diff.lsrk line '+r['line']+')')
    p=sp.run(cmd,stdout=sp.PIPE,text=True)
    data=json.loads(p.stdout)
    assert p.returncode==1 and not data['entry_errors'] and data['failed']>0,r
    caught.append(int(r['line']))
print(n,'selector cases passed, refused changes on lines',caught)
out=dict(three_arm=n,wasm=n,refused=caught,commands=fixed.commands)
Path('receipt.json').write_text(json.dumps(out))
if sys.argv[1]=='check':
    # Game Data owns this generator. Use the same pinned compiler and
    # compare the complete table whose renamed copy project.py checks.
    unicode_src=fixed.core.parent/'data/oracle/unicode.rs'
    Path('unicode.rs').write_bytes(unicode_src.read_bytes())
    run('rustc','--edition=2021','-O','unicode.rs','-o','unicode')
    table=run('./unicode')
    assert table==(home/'vendor/game/data/escape.lsrk').read_text()
    boundaries=table.count('\\x')//4
    print(boundaries,'Unicode boundaries matched')
    path=home/'evidence.json'
    obj=json.loads(path.read_text())
    obj['rungs']['2']['selector_followup']=out
    obj['rungs']['2']['unicode_boundaries']=boundaries
    obj['rungs']['3']['presentation_site']=json.loads(Path('../controls.json').read_text())['site']
    path.write_text(json.dumps(obj,indent=2)+'\n')
