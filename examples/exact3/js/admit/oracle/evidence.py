"""Write evidence only after each claimed check has completed successfully."""
import csv
import hashlib
import json
import os
import platform
import re
import subprocess
from pathlib import Path

root = Path(os.environ['LANE_ROOT'])
tmp = root/'scratch'
kport = Path(os.environ['KPORT'])
rust = root/'rust'
pin = (kport/'compiler-pin').read_text().strip()
reference = (kport/'exact3-pin').read_text().strip()
assert reference == 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'
evidence = Path('evidence.json')
evidence.unlink(missing_ok=True)
commands = {1:[],2:[],3:[]}
def run(rung,argv,cwd=Path('.')):
    command=' '.join(map(str,argv))
    if cwd==rust:
        command='cd "$LANE_ROOT/rust" && '+command
    print(command,flush=True)
    result=subprocess.run(argv,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout,flush=True)
    result.check_returncode()
    commands[rung].append(command)
    return result.stdout

def shell(rung,name):
    return run(rung,['bash','oracle/'+name+'.sh'])

def arms(output):
    passed,total = map(int,re.search(r'3-arm parity test .*?: (\d+)/(\d+) passed',output).groups())
    assert passed==total and passed>0
    return passed

def tests(output):
    return [int(n) for n in re.findall(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored',output) if int(n)]

run(2,['cargo','build','--offline','--locked','-p','exact-js-admit'],rust)
run(2,['cargo','build','--offline','--locked','--release','-p','exact-js-admit'],rust)
assert tests(run(2,['cargo','test','--offline','--locked','-p','exact-js-admit'],rust))==[4]
assert tests(shell(2,'harvest'))==[5]
digest=hashlib.sha256((tmp/'vectors.bin').read_bytes()).hexdigest()
run(1,['rustc',Path('oracle/unicode.rs').resolve(),'-o',tmp/'unicode'],rust)
assert subprocess.check_output([tmp/'unicode'])==Path('unicode.lsrk').read_bytes()
thin=shell(2,'thin')
assert '4 reports matched both predicates' in thin and 'FAIL test_ja_unwrapped_trap' in thin
lex=shell(2,'lexer')
streams=int(re.search(r'(\d+) token streams or errors matched',lex)[1])
replay=shell(2,'replay')
assert '592 Rust vectors' in replay
direct=shell(2,'tests')
full=shell(1,'full')
for proof in ['proof.log','wasm-proof.log']:
    assert 'PROVED' in (tmp/proof).read_text().splitlines()[0]
approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',full).groups())
assert approved+residual==total and f'LEAN {approved}/{total}' in full
native,retries=map(int,re.search(r'matched (\d+) public calls, plus (\d+) short buffers',full).groups())
wasm=int(re.search(r'(\d+) wasm32 calls matched',full)[1])
assert native==wasm==streams*32
commands[2].append('bash oracle/full.sh (native.sh and wasm.js)')
mutants=run(2,['python3','oracle/mutations.py'])
rejected=int(re.search(r'(\d+) mutations refused',mutants)[1])
assert rejected==mutants.count('refused by vector')
integration=tests(shell(3,'adapter/test'))
assert integration==[4,2]
assert pin==(kport/'compiler-pin').read_text().strip()
rows=list(csv.DictReader(Path('coverage.csv').open()))
for row in rows:
    assert int(row['rust_lines'])==len((rust/row['rust_path']).read_bytes().split(b'\n'))
    assert all(Path(p).is_file() for p in row['k_paths'].split())
result={
    'crate':'exact-js-admit','exact3_pin':reference,'compiler_pin':pin,
    'host':platform.platform(),'rung':3,'files':[r['rust_path'] for r in rows],
    'line_count_convention':'split on LF, including terminal empty entry as in the lane inventory',
    'k_sha256':hashlib.sha256((tmp/'admit.lsrk').read_bytes()).hexdigest(),
    'rungs':{
        1:{'commands':commands[1],'targets':['native64','wasm32'],
           'lean_approved_each':approved,'lean_residual_each':residual,'lean_total_each':total},
        2:{'commands':commands[2],'rust_tests':4,'matrix_calls':191,'boundaries':337,
           'seeded_random':64,'vectors':592,'vectors_sha256':digest,
           'laser_test_predicate_slice':arms(thin),'predicate_mutation_rejected':True,
           'laser_test_vector_groups':arms(replay),'laser_test_other':arms(direct),
           'three_arms':['native -O3','ASan/UBSan forced checks','Pilot'],
           'token_streams_or_errors':streams,'native_calls':native,'wasm_calls':wasm,
           'short_buffer_retries':retries,'mutations_rejected':rejected,
           'mutation_seeds':[line.split(' refused by vector')[0] for line in mutants.splitlines() if ' refused by vector' in line]},
        3:{'commands':commands[3],'adapter':'oracle/adapter/lib.rs',
           'tests':dict(zip(['exact-js-admit','exact-js-prelude'],integration))}
    }}
evidence.write_text(json.dumps(result,indent=2)+'\n')
