"""Publish a run only after all gates pass. Never modify the checkout."""
from limited import limited
import csv
import hashlib
import json
import os
import platform
import re
import subprocess
from pathlib import Path

if not __debug__:
    raise RuntimeError("Evidence requires Python assertions")
tmp = Path(os.environ['TMPDIR'])
rust = Path(os.environ['RUST_TREE'])
evidence = Path(os.environ['JA_OUTPUT'])/'evidence.json'
evidence.unlink(missing_ok=True)
pin = os.environ['K_PIN']
assert re.fullmatch('[a-f0-9]{40}',pin)
assert os.getenv('LASER_PIN',pin)==pin
reference = 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'
assert os.getenv('EXACT3_PIN',reference)==reference

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

# Record actual build identities. Binaries of a pin differ between hosts.
tools = {name:sha(os.environ[name]) for name in ('LASER','LASER_LEAN_CHECK')}
sources = {
    'src/analysis.rs':'a242e2103d6915688cdb3ba23295ea5d1fa4f2783bc2f10bbc1eb8235a639444',
    'src/lex.rs':'cddc65a257a4bb3c92bed3f78724c41a91a507b310cf5d417d3afbeb74743287',
    'src/lib.rs':'1e1fc5e69b6cc5508a5488e957135814e648aaea6e532c0adca95f39bd0f52d7',
    'tests/matrix.rs':'0d8a4ef101dcf58c32ee9189c65b1ff33d932af22c4947cf6c1bcfd63609ae82'}
for path,digest in sources.items():
    assert sha(rust/'js/admit'/path)==digest, path
rows=list(csv.DictReader(Path('coverage.csv').open()))
assert sorted(row['rust_path'] for row in rows)==sorted('js/admit/'+p for p in sources)
for row in rows:
    assert int(row['rust_lines'])==len((rust/row['rust_path']).read_bytes().split(b'\n'))
    assert all(Path(p).is_file() for p in row['k_paths'].split())
    assert row['status']==('replayed' if row['kind']=='test' else 'complete')

commands = {1:[],2:[],3:[]}
def run(rung,argv,cwd=Path('.')):
    command=' '.join(map(str,argv)).replace(str(tmp),'"$TMPDIR"')
    if cwd==rust:
        command='cd "$RUST_TREE" && '+command
    print(command,flush=True)
    output=limited(argv,cwd,3600 if 'oracle/mutations.py' in argv else 900)
    commands[rung].append(command)
    return output

def shell(rung,name):
    return run(rung,['bash','oracle/'+name+'.sh'])

def arms(output):
    passed,total = map(int,re.search(r'3-arm parity test .*?: (\d+)/(\d+) passed',output).groups())
    assert passed==total and passed>0
    return passed

def tests(output):
    return [int(n) for n in re.findall(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored',output) if int(n)]

rustc=run(2,['rustc','--version']).strip()
assert rustc.startswith('rustc 1.100.1 '),rustc
run(2,['python3','oracle/prepare.py'])
def cargo(action,*flags):
    return run(2,['cargo',action,'--offline','--locked','--manifest-path',tmp/'project/Cargo.toml',
                  *flags,'-p','exact-js-admit'],rust)
cargo('build')
cargo('build','--release')
stock=tests(cargo('test'))
assert stock==[4]
harvest=tests(shell(2,'harvest'))
assert harvest==[1,1,*stock,1]
assert (tmp/'matrix.lsrk').read_bytes()==Path('matrix.lsrk').read_bytes()
run(1,['rustc','oracle/unicode.rs','-o',tmp/'unicode'])
assert subprocess.check_output([tmp/'unicode'],timeout=90)==Path('unicode.lsrk').read_bytes()
commands[1].append('"$TMPDIR/unicode" | cmp - unicode.lsrk')
thin=shell(2,'thin')
predicate_rejected='FAIL test_ja_unwrapped_trap' in thin
assert '4 reports matched both predicates' in thin and predicate_rejected
lex=shell(2,'lexer')
streams=int(re.search(r'(\d+) token streams or errors matched',lex)[1])
build=shell(1,'build')
for proof in ['proof.log','wasm-proof.log']:
    assert 'PROVED' in (tmp/proof).read_text().splitlines()[0]
approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',build).groups())
assert approved+residual==total and approved>0
assert f'LEAN {approved}/{total}' in build and f'emitted={residual}, LEAN' in build
replay=shell(2,'replay')
groups=json.loads((tmp/'groups.json').read_text())
vectors=sum(groups.values())
assert f'{vectors} Rust vectors' in replay
direct=shell(2,'tests')
full=shell(2,'full')
native,retries=map(int,re.search(r'matched (\d+) public calls, plus (\d+) short buffers',full).groups())
resumed,retry_phases=re.search(r'(\d+) resumed calls, retry counts (\[.*?\])',full).groups()
retry_phases=json.loads(retry_phases)
assert all(retry_phases[1:])
large=int(re.search(r'(\d+) large source vectors passed',full)[1])
wasm=int(re.search(r'(\d+) wasm32 calls matched',full)[1])
assert native==wasm==streams*32 and large==4
assert retries==2*int((tmp/'fixture-count').read_text())
integration=tests(shell(3,'adapter/test'))
assert integration==[*stock,2,2]
mutants=run(2,['python3','oracle/mutations.py'])
hits=json.loads((tmp/'mutations.json').read_text())
assert hits and all(hits.values()) and f'{len(hits)} mutations refused' in mutants
assert f'{native} native mutation controls matched' in mutants
assert f'{wasm} wasm32 calls matched' in mutants
controls,raw=map(int,re.search(r'(\d+) vectors and (\d+) ABI checks matched',mutants).groups())
assert controls==vectors and raw>0
result={
    'crate':'exact-js-admit','exact3_pin':reference,'compiler_pin':pin,'rustc':rustc,'tool_sha256':tools,
    'host':platform.platform(),'rung':3,'files':[r['rust_path'] for r in rows],
    'line_count_convention':'split on LF, including terminal empty entry as in the inventory',
    'k_sha256':sha(tmp/'admit.lsrk'),
    'rungs':{
        1:{'commands':commands[1],'targets':['native64','wasm32'],
           'lean_approved_each':approved,'lean_residual_each':residual,'lean_total_each':total},
        2:{'commands':commands[2],'rust_tests':sum(stock),'harvest_tests':sum(harvest),
           'matrix_calls':groups['matrix'],'boundaries':groups['boundaries'],
           'audit_cases':groups['audit'],'seeded_random':groups['random'],
           'vectors':vectors,'vectors_sha256':sha(tmp/'vectors.bin'),
           'laser_test_predicate_slice':arms(thin),'predicate_mutation_rejected':predicate_rejected,
           'laser_test_vector_groups':arms(replay),'laser_test_other':arms(direct),
           'three_arms':['native -O3','ASan/UBSan forced checks','Pilot'],
           'token_streams_or_errors':streams,'native_calls':native,'wasm_calls':wasm,
           'short_buffer_retries':retries,'large_native_vectors':large,
           'resumed_calls':int(resumed),'retries_by_phase':retry_phases[1:],'raw_wasm_checks':raw,
           'mutations_rejected':len(hits),'mutation_seeds':list(hits),
           'mutation_native_rejections':sum(any('native' in h for h in v) for v in hits.values()),
           'mutation_wasm_rejections':sum(any('native' not in h for h in v) for v in hits.values())},
        3:{'commands':commands[3],'adapter':'oracle/adapter/lib.rs',
           'tests':dict(zip(['exact-js-admit','exact-js-prelude','adapter_growth'],integration))}
    }}
evidence.write_text(json.dumps(result,indent=2)+'\n')
print('Evidence written to',evidence)
