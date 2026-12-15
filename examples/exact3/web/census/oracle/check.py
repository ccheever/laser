import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

env = os.environ
work = Path(env['TMPDIR']).resolve().parent
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
source = work/'webcensus.lsrk'
lib = work/'libwebcensus.a'
vectors = Path('oracle/vectors.tsv')
report = dict(compiler_pin=env['K_PIN'], host=platform.platform(), failures=[])
stage = report['rung1'] = dict(commands=[])


def clean(s):
    for path, label in [(str(Path.cwd()), '$GROUP'), (str(work), '$WORK'),
                        (env.get('RUST_TREE'), '$RUST_TREE'), (laser, '$LASER'),
                        (env['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR'), (env['HOME'], '$HOME')]:
        if path:
            s = s.replace(path, label)
    return s


def run(*args, reject=False, **opts):
    label = clean(shlex.join(list(map(str, args))))
    print(label, flush=True)
    stage['commands'].append(label)
    p = subprocess.run(args, text=True, capture_output=True, **opts)
    if bool(p.returncode) != reject:
        raise RuntimeError(clean(label+'\n'+p.stdout[-2500:]+p.stderr[-5000:]))
    return p.stdout


def stage_sources():
    source.write_text(Path('census.lsrk').read_text())
    stage['sha256'] = hashlib.sha256(source.read_bytes()).hexdigest()


def build():
    for target in ['native64', 'wasm32']:
        data = json.loads(run(laser, 'verify', source, '--target='+target, '--lean', '--json'))
        assert data['ok'] and data['lean_certify_ok'] and data['verification_mode'] == 'lean4'
        passed = data['lean_approved_sites']
        stage[target] = dict(approved=passed, residual=data['lean_total_sites']-passed)
    run(laser, 'build', source, '--release', '--lean', '--emit-abi', work, '--static-lib', lib)
    run(laser, 'build', source, '--release', '--lean', '--target=wasm32', '-o', work/'webcensus.wasm')


def reference():
    rust = Path(env['RUST_TREE']).resolve()
    report.update(rust_pin=env['EXACT3_PIN'], rustc=run('rustc', '--version').strip())
    assert report['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    return rust


def harvest(rust):
    method = work/'method.rs'
    census = (rust/'web/src/census.rs').read_text()
    method.write_text(re.search(r'pub fn one_handler\(.*?\n    }', census, re.S)[0])
    run('rustc', '-O', '--edition=2021', 'oracle/harvest.rs', '-o', work/'harvest',
        env=dict(env, RUST_METHOD=str(method), CENSUS_TESTS=str(rust/'web/src/census_tests.rs')))
    fresh = run(work/'harvest')
    if mode == 'harvest':
        vectors.write_text(fresh)
    assert fresh == vectors.read_text(), 'oracle changed'


def tests():
    cases = []
    for line in vectors.read_text().splitlines():
        op, count, result = line.split('\t')
        assert op == 'one'
        cases.append(f'''pub fn test_web_census_{len(cases)}() -> bool:
	var dst: FixedArray[u8,32]=fixed_new()
	let n=web_census_one_handler(count: {count}, edit dst: dst.as_mut_slice())
	return n=={len(result)} and dst.as_slice().eq_at(0,b"{result}")
''')
    cases.append('''pub fn test_web_census_short() -> bool:
	var dst: FixedArray[u8,31]=fixed_new()
	return web_census_one_handler(count: 2, edit dst: dst.as_mut_slice())== -1
''')
    return '\n'.join(cases)


def replay():
    program = source.read_text()
    tail = tests()
    src = work/'replay.lsrk'
    src.write_text(program+'\n'+tail)
    data = json.loads(run(laser, 'test', src, '--json'))
    assert data['ok'] and data['passed'] == tail.count('pub fn test_web_')
    assert data['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    stage.update(passed=data['passed'], arms=data['arms'], vectors=len(vectors.read_text().splitlines()))
    wasm = work/'replay.wasm'
    run(laser, 'build', src, '--target=wasm32', '--release', '--lean', '-o', wasm)
    stage['wasm'] = json.loads(run('node', 'oracle/wasm.mjs', wasm, str(data['passed'])))
    stage['refused'] = []
    for good, bad in [('count<=1', 'count<1'), ('dst.len<why.len', 'dst.len<=why.len')]:
        assert program.count(good) == 1
        src.write_text(program.replace(good, bad)+'\n'+tail)
        data = json.loads(run(laser, 'test', src, '--json', reject=True))
        assert not data['ok'] and data['failed']
        stage['refused'].append(good)


def bench(rust):
    census = (rust/'web/src/census.rs').read_text()
    method = work/'method.rs'
    method.write_text(re.search(r'pub fn one_handler\(.*?\n    }', census, re.S)[0])
    run('rustc', '-O', '--edition=2021', 'oracle/bench.rs', '-L', work, '-lstatic=webcensus',
        '-o', work/'bench', env=dict(env, RUST_METHOD=str(method), BINDINGS=str(work/'webcensus.rs')))
    samples = []
    for arm in ['rust', 'k', 'k', 'rust', 'rust', 'k']:
        rss = work/'rss'
        ns = run('/usr/bin/time', '-o', rss, '-f', '%M', work/'bench', arm)
        sample = dict(arm=arm, ns=int(ns), peak_kib=int(rss.read_text()))
        samples.append(sample)
        print(sample)
    report.update(workload='one_handler', calls=1000000, samples=samples)
    Path('baseline.json').write_text(json.dumps(report, indent=2)+'\n')


def main():
    global stage
    assert mode in ['check', 'k', 'bench', 'harvest', 'replay']
    stage_sources()
    if mode == 'replay':
        return replay()
    build()
    stage = report['rung2'] = dict(commands=[])
    if mode != 'k':
        rust = reference()
        if mode == 'bench':
            return bench(rust)
        harvest(rust)
    replay()
    print(stage)


try:
    main()
except Exception as error:
    report['failures'].append(clean(repr(error)))
    raise
finally:
    if mode == 'check':
        Path('evidence.json').write_text(json.dumps(report, indent=2)+'\n')
