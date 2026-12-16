"""Small independent replays for entries that edit batches of typed rows."""
from pathlib import Path
import csv
import hashlib
import json
import subprocess
import sys

import section
from groups import fragment
from run import commands, here, laser, run, scratch, test, compiler_pin

root=here/'prepare'
oracle=root/'oracle'
section.folder=oracle
name=sys.argv[1]
mode=sys.argv[2] if len(sys.argv)>2 else 'check'
deps={'widths':['../shared.lsrk','prepare.lsrk','prepared.lsrk','analysis.lsrk'],
      'readers':['../shared.lsrk','../shared/discretionary.lsrk','prepared.lsrk']}[name]
target=scratch/name
target.mkdir(exist_ok=True)
def observe(base):
    if name!='widths': return
    path=base/'lines/prepare.rs'
    s=path.read_text()
    anchor='        let mut all_text_no_shy = true;'
    assert s.count(anchor)==1
    path.write_text(s.replace(anchor,'''        TE_ADVANCES.with(|v| *v.borrow_mut()=advances.clone());
'''+anchor)+'''
std::thread_local! { static TE_ADVANCES: std::cell::RefCell<Vec<f64>> = Default::default(); }
''')

plan=dict(probes={name:'lines/prepare.rs'},observe=observe)
if mode in ('record','check'):
    section.record(plan)
    if mode=='record': sys.exit()
    assert (scratch/(name+'.bin')).read_bytes()==(oracle/'vectors'/(name+'.bin')).read_bytes()
section.scratch=oracle/'vectors'
body,counts,digests=section.replay(plan)
body=(oracle/(name+'_test.lsrk')).read_text()+body[body.index('\n@export_abi\nfn test_te_'+name+'_0'):]
prefix='\n'.join(fragment((root/p).resolve()) for p in deps)+'\n'
source=root/(name+'.lsrk')
suite=prefix+fragment(source)+'\n'+body
path=target/source.name
path.write_bytes(source.read_bytes())
(target/'before').write_text(prefix)
(target/'after').write_text('\n'+body)
(target/'wasm.mjs').write_bytes((oracle/'wasm.mjs').read_bytes())
init='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi\n'
fast=init+f"""sed '/^from "/d' before {source.name} after > trial.lsrk &&
"$LASER" build trial.lsrk --target=wasm32 --release --lean -o replay.wasm && node wasm.mjs"""
full=fast+' && "$LASER" test trial.lsrk --target=native64 --native-timeout-ms 3600000 --json'
meta=root/(name+'-mutations.json')
table=meta.with_suffix('.tsv')
def sha(data):
    return hashlib.sha256(data).hexdigest()
proof=dict(pin=compiler_pin(),source=sha(source.read_bytes()),deps=sha(prefix.encode()),
           tests=sha(body.encode()),vectors=digests,driver=sha((target/'wasm.mjs').read_bytes()),
           commands=sha((fast+full).encode()),script=sha(Path(__file__).read_bytes()))
# Widths was sampled before the reader dispatch was added. Keep its
# original runner fingerprint. Recheck all files and both command strings.
if name=='widths' and mode=='check' and 'verifier' in json.loads(meta.read_text()):
    proof['verifier']=proof['script']
    proof['script']='4a5e5fe6301ea5064d79fbeecfdde934fd8b07108db66fb576c6256128ba93a9'
if mode=='sweep':
    result=subprocess.run(['kmutate',source.name,'--root','.', '--fast',fast,'--run',full,
                           '--max','40','--jobs','2','--out',str(table)],cwd=target)
    assert result.returncode in (0,1)
    proof['table']=sha(table.read_bytes())
    meta.write_text(json.dumps(proof,indent=2)+'\n')
else:
    passed=test(suite,name+'_test')
    run(laser,'build',name+'_test.lsrk','--release','--lean','--target=wasm32','-o','replay.wasm')
    wasm=int(run('node',oracle/'wasm.mjs'))
    assert wasm==passed
    if mode=='check':
        proof['table']=sha(table.read_bytes())
        assert proof==json.loads(meta.read_text()), 'stale sweep for '+name
        with table.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['file']==source.name for r in rows)
        survivors=[r for r in rows if r['result']!='refused']
        with (root/'mutation-survivors.tsv').open() as f:
            reasons={(r['file'],r['line']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
        for r in survivors:
            assert r['result'].lower()=='survived' and (r['file'],r['line']) in reasons,r
        result=dict(commands=commands,wasm=wasm,passed_per_arm=passed,vectors=counts,
                    sweep=proof,tried=len(rows),survivors=survivors)
        (scratch/(name+'-result.json')).write_text(json.dumps(result,indent=2)+'\n')
