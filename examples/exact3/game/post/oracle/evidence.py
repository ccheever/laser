import collections
import csv
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

work = Path(os.environ['W'])

def load(name):
    return json.loads((work/name).read_text())

def version(*args):
    return subprocess.check_output(args, text=True).strip()

lean, tests, bad, wasm, owner = map(load, ['lean', 'test', 'bad', 'wasm.json', 'store.json'])
assert lean['ok'] and lean['lean_certify_ok']
assert tests['ok'] and tests['passed'] and len(tests['entries']) == 1
assert tests['entries'][0]['status'] == 'complete'
assert bad['failed'] and not bad['ok'] and bad['entries'][0]['status'] == 'complete'
refused = [f['test'] for f in bad['failures']]
for group in wasm:
    assert 'test_gp_'+group in refused, group
rows = Path('oracle/vectors').read_text().splitlines()
assert wasm == collections.Counter(line.split()[0] for line in rows)
for path in ('linked','vectors'):
    assert (work/path).read_text().splitlines() == rows
skipped = (work/'skipped').read_text().splitlines()
assert len(skipped) == len(rows)
changes = sum(a != b for a,b in zip(rows,skipped))
assert changes > 0
compiler = version(os.environ['LASER'], '--version')
assert os.environ['K_PIN'] in compiler
rust=version('rustc','--version')
if os.environ.get('RUSTUP_TOOLCHAIN'):
    assert rust.split()[1]==os.environ['RUSTUP_TOOLCHAIN'].split('-')[0]
evidence = dict(host=platform.platform(), rust=rust,
                exact3=os.environ['EXACT3_PIN'], laser=compiler,
                rung1=dict(commands=[
                    'laser verify post.lsrk --lean --json',
                    'laser build post.lsrk --lean --release --emit-abi abi --static-lib libgp.a',
                    'laser build post.lsrk --lean --release --target=wasm32 -o post.wasm',
                    'bash oracle/store.sh'],
                    functions=lean['total_fns'], approved=lean['lean_approved_sites'],
                    residual=lean['lean_total_sites']-lean['lean_approved_sites'],
                    native_owner=owner['lean_ir'], owner_residual=owner['checks_emitted'],
                    scale_checks=int((work/'owner-count').read_text())),
                rung2=dict(commands=[
                    'cargo build -p exact-game-post -p exact-game-2d -p exact-game-mesh --lib --offline --locked --release --message-format=json',
                    'node oracle/wasm.mjs post.wasm', 'bash oracle/adapter/compare.sh',
                    'bash oracle/adapter/skip.sh', 'laser test test.lsrk --json', 'laser test bad.lsrk --json'],
                    cases=wasm, wasm_rows=len(rows), linked_rows=len(rows),
                    bypass_differences=changes, tests=tests['passed'], arms=tests['arms'],
                    combined_mutant_failed_tests=refused, platform=(work/'deltas').read_text().strip()))
# Audit the ledger against actual source files, including unterminated final lines.
root=Path(os.environ['RUST_TREE'])
with open('coverage.csv',newline='') as f:
    ledger=list(csv.DictReader(f))
files={str(p.relative_to(root)) for top in ('src','tests','examples')
       for p in (root/'game/post'/top).rglob('*.rs')}
assert len(ledger)==len(files) and {r['rust_path'] for r in ledger}==files
for row in ledger:
    assert int(row['rust_lines'])==(root/row['rust_path']).read_bytes().count(b'\n'),row
    assert row['kind']!='test' or row['status'] in ('untouched','replayed')
    assert all(Path(k).exists() for k in row['k_paths'].split()),row
evidence['coverage']=dict(files=len(ledger),lines=sum(int(r['rust_lines']) for r in ledger),
    rungs=dict(sorted(collections.Counter(r['rung'] for r in ledger).items())))
stage, stage_test = load('stage.json'), load('stage-test.json')
assert stage['ok'] and stage_test['ok'] and stage_test['passed']
evidence['rung1']['stage'] = dict(approved=stage['lean_approved'],
                                  residual=stage['lean_total']-stage['lean_approved'])
evidence['rung1']['commands'].append('bash oracle/stage.sh')
stream=(work/'args.frames').read_bytes()
assert stream == (work/'adapter.args.frames').read_bytes()
n=0
packets=0
while n<len(stream):
    length=int.from_bytes(stream[n:n+4],'little')
    assert length and n+4+length <= len(stream)
    n+=4+length
    packets+=1
direct = (work/'direct.log').read_text()
passed=int(re.search(r'test result: ok. (\d+) passed',direct)[1])
assert passed and packets
evidence['rung2'].update(stage_tests=stage_test['passed'], direct_rust_tests=passed,
                         command_and_shader_bytes=n, packets=packets)
evidence['rung2']['commands'].append('bash oracle/direct.sh')
example=(work/'example.bytes').read_bytes()
assert example == (work/'adapter.example.bytes').read_bytes()
assert int.from_bytes(example[:4],'little') == len(example)-4
at=4
frames=0
while at < len(example):
    size=int.from_bytes(example[at:at+4],'little')
    assert size and at+4+size<=len(example)
    at+=4+size
    frames+=1
assert frames==16
evidence['rung2'].update(example_bytes=at,example_frames=frames)
plans, faults = load("plans.json"), load("fault-plans.json")
limits=load('refuse.json')
relaxed=load('unsafe-capacity.json')
assert limits['ok'] and limits['passed']==5
assert not relaxed['ok'] and relaxed['failed']==5
assert {t['name'] for t in limits['entries'][0]['tests']}=={t['test'] for t in relaxed['failures']}
evidence['rung2'].update(refusal_tests=limits['passed'],refused_limit_faults=relaxed['failed'])
evidence['rung2']['commands'].append('bash oracle/refusals.sh')
for item in (plans,faults,stage_test,limits,relaxed):
    assert len(item['entries'])==1 and item['entries'][0]['status']=='complete'
    assert item['arms']==tests['arms']
assert plans['ok'] and plans['passed']==2 and faults['failed']==2
assert {x['test'] for x in faults['failures']}=={'test_gp_plans','test_gp_sizes'}
vectors=Path('oracle/plans.txt').read_bytes()
assert vectors == (work/'stock.plans').read_bytes() == (work/'overlay.plans').read_bytes()
evidence['rung2'].update(plans=dict(collections.Counter(r.split()[0] for r in vectors.decode().splitlines())),
                         plan_tests=plans['passed'],refused_plan_faults=faults['failed'])
evidence['rung2']['commands'].append('bash oracle/plans.sh')
extra=load('wasm-frame.json')
assert extra==dict(post=1280,scale=192,frames=frames,stages=10)
evidence['rung2']['wasm_plan_and_frame_checks']=extra
evidence['rung2']['wasm_rows']+=extra['post']+extra['scale']
evidence['rung2']['linked_rows']+=extra['post']+extra['scale']
evidence['rung2']['commands'].append('node oracle/wasm-frame.mjs "$W"')
observer, wrong=load('observer.json'), load('fault-observer.json')
assert observer['ok'] and observer['passed']==3 and not wrong['ok'] and wrong['failed']==3
for trial in (observer,wrong):
    assert trial['arms']==tests['arms'] and len(trial['entries'])==1
    assert trial['entries'][0]['status']=='complete'
assert {x['test'] for x in wrong['failures']}=={'test_gp_render_tokens','test_gp_render_time','test_gp_render_target'}
assert (work/'renderer.hex').read_bytes()==Path('oracle/renderer.hex').read_bytes()
evidence['rung2']['renderer_only']={
    'command':'bash oracle/renderer.sh','tests':observer['passed'],'refused_faults':wrong['failed'],
    'cases':['linear::an_attributes_name_and_a_longer_identifier_are_not_a_helpers',
             'cinematic_post::shader_assemble_with_time_exposes_exact_globals_time',
             'lit::registration_names_the_producer_with_a_wrong_declared_target']}
subs=load("substitutions.json")
entries={name for name,kind in subs}
assert entries and len(subs)==2*len(entries)
assert all({kind for key,kind in subs if key==name}=={"skip","discard"} for name in entries)
evidence["rung2"]["source_controls"]=dict(entries=len(entries),refused=len(subs))
typed=(work/"stock.typed").read_bytes()
assert typed and typed==(work/"overlay.typed").read_bytes()
destinations=[line for line in typed.splitlines() if line.startswith(b'pass ')]
parameters=[line for line in typed.splitlines() if line.startswith(b'parameter ')]
assert destinations and parameters
evidence['rung2']['parameter_panic_comparisons']=sum(not row.endswith(b'"ok"') for row in parameters)
evidence["rung2"]["typed_parameter_rows"]=len(typed.splitlines())-len(destinations)-len(parameters)
evidence["rung2"]["destinations"]=len(destinations)
commands=load("pass-test.json")
assert commands["ok"] and commands["arms"]==tests["arms"] and commands["passed"]
assert commands["entries"][0]["status"]=="complete"
evidence["rung2"]["commands"].append("bash oracle/pass_test.sh abi")
evidence["rung2"]["command_tests"]=commands["passed"]
evidence["rung2"]["pass_sweep"]=json.loads(version("python3","oracle/pass_sweep.py"))
generated=load("generated.json")
for key in ("pack","blend","publish","settle","scope","stage","framing","numbered"):
    assert generated[key]>=1000000
evidence["rung2"]["generated"]=generated
evidence["rung2"]["commands"].append("bash oracle/generated.sh 1000000")
for name in ("owner","blend"):
    fast=load("fast-"+name+".json")
    assert fast["ok"] and fast["passed"] and fast["entries"][0]["status"]=="complete"
    evidence["rung2"][name+"_tests"]=fast["passed"]
quick={}
for name in ("builtins","agx","payload","presets"):
    run=load('quick-'+name+'.json')
    assert run['ok'] and run['passed'] and run['arms']==tests['arms']
    assert len(run['entries'])==1 and run['entries'][0]['status']=='complete'
    quick[name]=run['passed']
evidence["rung2"]["commands"].append("GP_FILE=<module> python3 oracle/audit/quick.py all")
evidence["rung2"]["focused_tests"]=quick
evidence["rung2"]["sample"]=json.loads(version("python3","oracle/audit/verify.py"))
def totals(path):
    log=(work/path).read_text()
    results=re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    return dict(passed=sum(int(r[1]) for r in results),failed=sum(int(r[2]) for r in results),
                ignored=sum(int(r[3]) for r in results),targets=len(results))
if len(sys.argv)>1:
    status=int(sys.argv[1])
    command='cargo test --offline --locked -p exact-game-post -p exact-game-sky --no-fail-fast'
    integration=dict(command=command,exit=status)
    if (work/'integration.log').exists():
        integration['standard']=totals('integration.log')
    if (work/'all.log').exists():
        integration['extra_command']='POST_CALLS=1 '+command+' -- --include-ignored --show-output --test-threads=1'
        integration['including_ignored']=totals('all.log')
    if not status:
        summary=load('trace.json')
        integration['bun']=(work/'bun-version').read_text().strip()
        integration['tests_by_source']=summary
        for path in ['integration.log','all.log']:
            log=(work/path).read_text()
            assert 'exact_game_post' in log and 'exact_game_sky' in log and 'FAILED' not in log
        assert integration['including_ignored']['ignored']==0
        assert integration['including_ignored']['passed']==sum(r['cases'] for r in summary.values())
    evidence['rung3' if not status else 'integration_attempt']=integration
(work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print('Evidence in',work/'evidence.json')
