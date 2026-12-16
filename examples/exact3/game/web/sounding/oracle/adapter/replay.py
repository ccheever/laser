"""Rerun every already-built test binary serially, preserving the first results."""
import hashlib,json,os,re,subprocess,sys
from pathlib import Path as P

out=P(os.environ['CARGO_TARGET_DIR'])/'port-sounding'
game=P(os.environ['RUST_TREE'])/'game'
art=P(sys.argv[1]) if len(sys.argv)>1 else out/'artifacts.jsonl'
stock={}
for row in art.read_text().splitlines():
    if row.startswith('{'):
        a=json.loads(row)
        if a.get('executable') and a.get('profile',{}).get('test'):
            stock[P(a['target']['src_path']).resolve()]=P(a['executable'])

def test(exe,folder,tag):
    r=subprocess.run([exe,'--test-threads=1'],cwd=folder,text=True,capture_output=True)
    (out/(tag+'.log')).write_text(r.stdout+r.stderr)
    tally=re.search(r'(\d+) passed; (\d+) failed; (\d+) ignored;',r.stdout)
    assert tally,r.stderr[-400:]
    passed,failed,ignored=map(int,tally.groups())
    names=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',r.stdout,re.M))
    assert len(names)==failed and (r.returncode==0)==(failed==0)
    print(tag,passed,failed,ignored,flush=True)
    return dict(passed=passed,failed=failed,ignored=ignored,failures=names,
                sha256=hashlib.sha256(exe.read_bytes()).hexdigest())

original=json.loads((out/'test_results.json').read_text())
assert len(original)==8
result={}
for key in sorted(original,key=lambda k:(not k.endswith('quiet.rs'),k)):
    folder=game/P(key).parent
    path=folder/'tests'/P(key).name
    run=test(out/('check_'+path.stem),folder,'replay-'+path.stem)
    if path.stem=='quiet' or run['failed']:
        run['stock']=test(stock[path.resolve()],folder,'control-'+path.stem)
    assert sum(run[k] for k in ('passed','failed','ignored'))==sum(original[key][k] for k in ('passed','failed','ignored'))
    result[key]=run
    (out/'serial.json').write_text(json.dumps(result,indent=2))
assert all(r['failures']==r.get('stock',{}).get('failures',[]) for r in result.values())
