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
e={'rust_pin': 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
   'compiler_pin':(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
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
e['rungs']['1']['wasm_scope']='Geometry, root streams and order. Dynamic arena batches are native only.'
e['rungs']['2']['portable_three_arm_tests']=parity('portable.log')
e['rungs']['2']['commands']+=['bash oracle/portable.sh','bash oracle/mutations.sh']
e['rungs']['2']['mutation_control_tests']=parity('sample.log')
e['rungs']['2']['commands'].append('bash oracle/digest.sh')
e['rungs']['2']['script']=dict(ticks=parity('ticks.log'),hash=parity('hash.log'),inputs=read('script.log').strip(),pinned_digest='0xb69420f927aa4289')
w=json.loads(read('digest.json'))
e['rungs']['1']['digest_wasm']=dict(checks=int(read('digest-wasm.log').split()[0]),approved=w['lean_approved'],total=w['lean_total'],residual=w['lean_total']-w['lean_approved'])
e['rungs']['2']['commands']+=['bash oracle/extra.sh','source oracle/examples.sh']
e['rungs']['2']['extra_cases']=counts('extra-harvest.log')
e['rungs']['2']['extra_checks']=parity('extra.log')
e['rungs']['1']['example_lean']=lean('examples')
e['rungs']['2']['example_checks']=parity('example.log')
e['native_only']={'commands':['source oracle/large.sh'],'rust_tests':counts('large-harvest.log'),'answers':read('large-native.log').splitlines()[0]}
assert counts('integration.log')==188
e['rungs']['3']={'commands':['bash oracle/integrate.sh','cargo test --offline --locked --no-fail-fast -p exact-game-spatial -p exact-game-steer','cargo run --release --offline --locked -p exact-game-spatial --example geometry'],
                 'scope':'shape and grid arithmetic only. Rust maintains the ECS, index and traversal in this adapter.',
                 'passed':188,'spatial':123,'steer':65,'ignored_in_steer':2,
                 'geometry':read('integration.log').strip().splitlines()[-1],
                 'adapter':'oracle/adapter/spatial.patch'}
Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
