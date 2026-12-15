"""Write evidence only after the full gate. Keep the ignored failures separate."""
from collections import Counter
from pathlib import Path
import csv
import json
import os
import platform
import re

def pin(name, fallback):
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT'])/name).read_text().strip()
    return os.environ.get(name.replace('-', '_').upper(),fallback)
reference = Path(os.environ['RUST_TREE'])
scratch = Path(os.environ['EA_BUILD'])

def read(name):
    return (scratch/name).read_text()

def tests(log):
    result = re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',read(log))
    assert result and 'test result: FAILED' not in read(log)
    return {name:sum(int(r[i]) for r in result) for i,name in enumerate(['passed','ignored'])}

def cases(log, result='ok'):
    return sorted(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. '+result+r'$',read(log),re.M))

def traces(cfg):
    hits = Counter(line.split('|',1)[0] for line in read(cfg+'.calls').splitlines())
    names = cases(cfg+'.harvest','FAILED' if cfg=='ignored' else 'ok')
    assert set(hits).issubset(names)
    if cfg!='ignored': assert len(names)==tests(cfg+'.harvest')['passed']
    return {name:hits[name] for name in names}

proofs = {}
for target in ['native64','wasm32']:
    proof = json.loads(read(target+'.json'))
    assert proof['ok'] and proof['lean_certify_ok'] and proof['verification_mode']=='lean4'
    approved = proof['lean_approved_sites']
    proofs[target] = dict(approved=approved, residual=proof['lean_total_sites']-approved)

cfgs = ['default','selected']
for cfg in cfgs:
    assert cases(cfg+'.harvest') == cases(cfg+'.adapter')
    assert tests(cfg+'.harvest') == tests(cfg+'.adapter')
traced = {cfg:traces(cfg) for cfg in cfgs+['ignored']}
failures = {phase:cases('ignored.'+phase,'FAILED') for phase in ['stock','harvest','adapter']}
assert failures['stock']==failures['harvest']==failures['adapter']
answers = Counter(line.split()[0] for line in read('answers').splitlines())
call_count = sum(sum(counts.values()) for counts in traced.values())
assert sum(answers.values()) >= call_count

log = read('check.log')
def count(pattern):
    return int(re.search(pattern,log)[1])

passed = count(r'3-arm parity test [^\n]+: (\d+)/')
wasm = count(r'(\d+) Wasm tests passed')
chunks = read('replay.lsrk').count('pub fn test_ea_replay_')
assert passed==wasm==chunks+read('api.lsrk').count('pub fn test_')
lean_wasm = re.search(r'LEAN (\d+)/(\d+)',log)
mutations = int(re.search(r'(\d+) mutations refused',read('mutations.log'))[1])
# Every framed host request must reach K unmodified and in trace order.
requests = [line.split('|',1)[1] for cfg in cfgs+['ignored']
            for line in read(cfg+'.calls').splitlines() if '|request ' in line]
assert requests == [line for line in read('answers').splitlines() if line.startswith('request ')]
methods = Counter(line.split()[1] for line in requests)
matrix = read('matrix.log')
matrix_n=int(re.search(r'3-arm parity test [^\n]+: (\d+)/', matrix)[1])
assert matrix_n==int(re.search(r'(\d+) Wasm tests passed',matrix)[1])
assert matrix_n==read('matrix.lsrk').count('pub fn test_ea_')
choices = {cfg:int(re.search('^'+cfg+r' (\d+) rows and one drawing selection',matrix,re.M)[1]) for cfg in cfgs}
assert matrix_n==sum(choices.values())+len(cfgs)
matrix_mutations=matrix.count('FAIL test_ea_')
assert matrix_mutations==3
matrix_lean=re.search(r'LEAN (\d+)/(\d+)',matrix)
matrix_proof=json.loads(read('matrix.native64.json'))
assert matrix_proof['lean_certify_ok'] and matrix_proof['ok']
proofs['matrix_native64']=dict(approved=matrix_proof['lean_approved_sites'],
    residual=matrix_proof['lean_total_sites']-matrix_proof['lean_approved_sites'])
proofs['matrix_wasm32']=dict(approved=int(matrix_lean[1]), residual=int(matrix_lean[2])-int(matrix_lean[1]))
for cfg in cfgs:
    assert cases(cfg+'.matrix')==['completion_matrix','drawing_reply_selection_matches_the_build_configuration']
    assert traced[cfg]['completion_matrix']>0
rows = list(csv.DictReader(Path('coverage.csv').open()))
assert len(rows)==len(set(row['rust_path'] for row in rows))==22
for row in rows:
    assert all(Path(path).is_file() for path in row['k_paths'].split())
    if row['status']=='replayed':
        module = Path(row['rust_path']).stem
        if module=='completions':
            assert all(choices.values())
            continue
        hits = [n for cfg in cfgs for name,n in traced[cfg].items()
                if name.startswith(module+'::') or (module=='posted' and '::' not in name
                   and name not in ('completion_matrix','drawing_reply_selection_matches_the_build_configuration'))]
        assert hits and all(hits),module
        if module=='native':
            assert len(traced['ignored'])==2 and all(traced['ignored'].values())
rungs = {
    '1':dict(command='bash oracle/check.sh',lean=proofs,
             builds=['native64 --release --lean --emit-abi','wasm32 --release --lean'],
             wasm_with_vectors=dict(approved=int(lean_wasm[1]),residual=int(lean_wasm[2])-int(lean_wasm[1]))),
    '2':dict(commands=['bash oracle/matrix.sh','bash oracle/check-matrix.sh','bash oracle/harvest.sh','bash oracle/vectors.sh','python3 oracle/pack.py',
                       'python3 oracle/pack.py --small','bash oracle/check.sh','python3 oracle/mutate.py'],
             harvest={cfg:tests(cfg+'.harvest') for cfg in cfgs},
             harvested_calls=call_count, vectors=dict(answers), total=sum(answers.values())+matrix_n,
             receiver_completions_by_method=methods,
             matrix=dict(rows=choices,drawing_selections=len(choices),passed=matrix_n,mutations_refused=matrix_mutations),
             supplementary=sum(answers.values())-call_count, chunks=chunks,
             three_arm_passed=passed+matrix_n, wasm_passed=wasm+matrix_n, mutations_refused=mutations+matrix_mutations,
             native_comparisons=dict(admission=count(r'(\d+) admission verdicts'),
                 generations=count(r'(\d+) distinct generations'),arrival=count(r'(\d+) arrivals matched'),
                 viewport=count(r'(\d+) viewport cases matched')),
             calls_by_test=traced),
    '3':dict(command='bash oracle/adapter/run.sh',api={cfg:tests(cfg+'.adapter') for cfg in cfgs},
             collection_cases=len(read('door.adapter').splitlines()),
             wire_cases=len(read('wire.adapter').splitlines()), image_batches=len(read('batches').splitlines()),
             dependent={'exact-engine-worker':tests('worker.adapter')})
}
results = dict(rust=pin('exact3-pin','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),compiler=pin('compiler-pin','unreported'),
               host=platform.platform(), command='bash check.sh',rungs=rungs,
               upstream_ignored=dict(commands=['bash oracle/ignored.sh '+phase for phase in failures],failed=failures,
                   observed=re.findall(r'^\[\(.*$',read('ignored.stock'),re.M)),
               rows_by_rung=dict(Counter(r['rung'] for r in rows)))
Path('evidence.json').write_text(json.dumps(results,indent=2)+'\n')
print('K checks',passed+matrix_n,'vectors',sum(answers.values())+matrix_n,'mutations refused',mutations+matrix_mutations,'Lean',proofs)
