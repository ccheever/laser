import collections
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
evidence = dict(host=platform.platform(), rust=version('rustc','--version'),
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
if len(sys.argv)>1:
    log=(work/'integration.log').read_text()
    results = re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;', log)
    status=int(sys.argv[1])
    evidence['integration']=dict(command='cargo test --offline --locked -p exact-game-post -p exact-game-sky --no-fail-fast',
                                 exit=status, results=results,
                                 passed=sum(int(r[1]) for r in results), failed=sum(int(r[2]) for r in results))
    if not status:
        assert results and 'exact_game_sky' in log and 'exact_game_post' in log
Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
