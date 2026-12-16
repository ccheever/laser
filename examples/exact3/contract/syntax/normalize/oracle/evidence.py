"""Check the individual reports before publishing the group evidence."""
import hashlib,os,json,re,platform,subprocess
from pathlib import Path
from audit import audit
from boundaries import faults
from parity import inputs,checked
def counts(file,pattern):
    return list(map(int,re.search(pattern,Path(file).read_text()).groups()))
def suites(path):
    suite=None
    totals={}
    for line in Path(path).read_text().splitlines():
        if 'Running ' in line or 'Doc-tests ' in line:
            suite='contract-validate' if re.search('contract[-_]validate|allowlist_regressions',line) else 'contract-syntax'
        if line.startswith('test result:'):
            assert 'ok.' in line and ' 0 failed' in line and suite
            totals[suite]=totals.get(suite,0)+int(re.search(r'(\d+) passed',line)[1])
    return totals
approved,sites=counts("verify.log",r"(\d+)/(\d+) sites Lean-certified")
focused,checks=counts("native.log",r"(\d+)/(\d+) CheckIr sites approved by Lean")
for file in ('graph.log','wasm.log'):
    assert counts(file,r'LEAN (\d+)/(\d+)')==[approved,sites]
calls,distinct=counts('calls.log',r'calls (\d+) distinct projected trees (\d+)')
vectors,changed,errors,diff=counts("compare.log",r'cases (\d+) changed (\d+) errors (\d+) mismatches (\d+)')
assert not diff and vectors==len(Path('hashes.txt').read_text().splitlines())
assert vectors==counts('wasm-run.log',r'(\d+) Wasm comparisons passed')[0]
batches=inputs()
tests=sum(checked(p,p.with_suffix('.json')) for p in batches)
assert tests==vectors+1
guards=checked(Path('guards.lsrk'),Path('guards.json'))
assert 'loan limits and retry passed' in Path('compare.log').read_text()
seed,generated,rejections,miss=counts("generated.log",r'seed (\d+) generated (\d+) errors (\d+) mismatches (\d+)')
assert generated>=1_000_000 and 0<rejections<generated and miss==0
reached=json.loads(Path('reached.json').read_text())
mutations=audit()
extra=json.loads(Path('boundaries.json').read_text())
assert set(extra)=={name for name,_,_ in faults}
assert all(1<=n<=vectors for key,n in extra.items() if key!="grid zero sentinel")
assert extra["grid zero sentinel"] is None
rust=suites('integrated.log')
assert rust['contract-syntax']==suites('harvest.log')['contract-syntax']>0
assert rust['contract-validate']>0
assert counts('probe.log',r'compared (\d+) adapted trees')==[vectors]
assert 'normalization not observed' in Path('skip.log').read_text()
assert 'test result: FAILED' in Path('skip.log').read_text()
assert 'test result: ok. 2 passed' in Path('probe.log').read_text()
assert 'test result: ok. 1 passed' in Path('challenge.log').read_text()
for which in ('rust-only','discard'):
    failure=Path(which+'.log').read_text()
    assert 'test result: FAILED' in failure and 'K answer not observed' in failure
def fingerprint(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()
report=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.platform(),
 rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
 command="./check.sh",rung1=dict(commands=[
 "python3 -B ../oracle/join.py . lex tree members walk normalize",
 "laser verify graph.lsrk --lean", "laser build graph.lsrk --release --lean",
 "laser build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_normalize_merged -o norm.wasm",
 "laser build norm.lsrk --release --lean --emit-abi abi --static-lib libnorm.a"],
 joined=dict(approved=approved,residual=sites-approved),focused=dict(approved=focused,residual=checks-focused)),
 rung2=dict(commands=["cargo test --offline --locked -p contract-syntax (capture)",
 "cargo build --offline --locked --release -p contract-syntax", "./driver", "node oracle/wasm.js",
 "laser test <replay> --pilot-fuel 500000000 --native-timeout-ms 3600000 --json", "bash oracle/mutate.sh (verify or run kmutate --fast --max 40 --jobs 2 --seed 41 per file)",
 "python3 -B oracle/guards.py (verify or retest surviving changes)", "python3 -B oracle/progress.py", "./driver generate", "python3 -B oracle/reached.py"],
 reached=reached,generated=dict(seed=seed,inputs=generated,errors=rejections,mismatches=miss),
 normalization_calls=calls,distinct_projected_inputs=distinct,added= vectors-distinct,
 vectors=vectors,changed=changed,errors=errors,mismatches=diff,wasm=vectors,
 vector_sha256=hashlib.sha256(Path('loans.bin').read_bytes()).hexdigest(),
 batches=len(batches)+1,guard_tests=guards,passed_per_arm=tests+guards,arms=['native-o3','native-asan-ubsan','pilot'],
 additional_fault_first_mismatch=extra,seeded=len(mutations),refused=sum(m['result']!='equivalent' for m in mutations),
 initial_refusals=sum(m['result']=='refused' for m in mutations),
 guard_refusals=sum(m['result']=='guard' for m in mutations),
 equivalent_survivors=sum(m['result']=='equivalent' for m in mutations),
 sweep_sha256=fingerprint('sweep.json'),guards_sha256=fingerprint('guards-run.json'),progress_sha256=fingerprint('progress.json'),
 cached_files=Path('mutation-run.log').read_text().count('verified sample '),
 retests_sha256=fingerprint("retests.tsv"),loan_boundary_test=True),
 rung3=dict(commands=["cargo test --offline --locked -p contract-syntax -p contract-validate",
 "cargo test --offline --locked -p contract-syntax --test norm_probe (also with NORM_SKIP=1)",
 "python3 -B oracle/adapter/control.py"],
 unmodified=rust,additional_adapter_replays=vectors,bypass_refused=True,challenge_entry="normalize_merged",
 changed_k_answer_observed=True,rust_only_refused=True,discarded_k_answer_refused=True))
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
