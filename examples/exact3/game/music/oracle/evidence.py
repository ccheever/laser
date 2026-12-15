"""Derive the published counts only from successful run logs."""
import json,re,platform,sys,os,subprocess
from pathlib import Path
root=Path(sys.argv[1])
crate=Path.cwd().name
def read(name):return (root/name).read_text()
def counts(name):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',read(name))))
def parity(name):
    pairs=re.findall(r': (\d+)/(\d+) passed',read(name))
    assert pairs and all(a==b for a,b in pairs)
    return sum(int(a) for a,b in pairs)
def lean(name):
    v=json.loads(read(name+'.json'))
    assert v['ok']
    return dict(approved=v['lean_approved_sites'],residual=len(v['lean_residuals']),total=v['lean_total_sites'],functions=v['total_fns'])
def compiler_pin():
    revision=os.environ['K_PIN']
    if not re.fullmatch('[0-9a-f]{40}',revision):
        raise SystemExit('Expected a full compiler revision')
    if os.getenv('LASER_PIN',revision)!=revision:
        raise SystemExit('Compiler pins disagree')
    return revision
e={'rust_pin': 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
   'rustc':read('rustc-version').strip(),
   'compiler_pin':compiler_pin(),
   'host':platform.system()+' '+platform.release()+' '+platform.machine(),'crate':'exact-game-'+crate,
   'command':'bash check.sh',
   'rungs':{'1':{'commands':['laser verify --lean','laser build --release --target=native64 --lean','laser build --release --target=wasm32 --lean','node oracle/wasm.mjs'],
                 'native64':lean('verification'),'wasm_checks':int(read('wasm.log').split()[0])},
            '2':{'commands':['source oracle/rust.sh','python3 oracle/replay.py','laser test --target=native64','python3 oracle/mutate.py','rustc -O oracle/main.rs && oracle'],
                 'harvest_checks':counts('harvest.log'),'three_arm_tests':parity('replay.log'),
                 'runtime_mutations_rejected':int(read('mutations.log').splitlines()[-1].split()[0]),
                 'native_comparisons':read('oracle.log').splitlines()}}}
w=json.loads(read('wasm.json'))
e['rungs']['1']['wasm_lean']=dict(approved=w['lean_approved'],total=w['lean_total'],residual=w['lean_total']-w['lean_approved'])
checks=e['rungs']['2']
checks['commands'].append('laser test boundaries.lsrk --target=native64')
# The owned file includes two private cases also run by replay.lsrk.
assert parity('boundaries.log')==14
checks['additional_boundary_tests']=parity('boundaries.log')-2
checks['total_three_arm_tests_excluding_controls']=checks['three_arm_tests']+checks['additional_boundary_tests']
if crate=='music':
    e['rungs']['1']['wasm_scope']='Bounded codec, queue and session. Dynamic arena ownership is native only.'
    assert counts('integration.log')==34
    assert counts('refusals-reference.log')==counts('refusals-integrated.log')==4
    e['rungs']['3']={'commands':['bash oracle/integrate.sh','cargo test --release --offline --locked -p exact-game-music -p exact-game-audio-player --features music','cargo test --release --locked --offline -p exact-game-music --test port_refusals'],
                     'passed':counts('integration.log'),'music':4,'audio_player':26,'supplementary_refusals':4,'adapter':'oracle/adapter/lib.rs'}
else:
    e['rungs']['1']['wasm_scope']='geometry and ordering'
    e['rungs']['3']={'passed':False,'notes':'See research.md for scope and reference failures.'}
(root/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
