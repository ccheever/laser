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
    for path, label in [(str(Path.cwd().parent), '$WEB'), (str(Path.cwd()), '$GROUP'), (str(work), '$WORK'),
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
    return p.stdout+p.stderr if reject else p.stdout


def stage_sources():
    latest = max(p.name for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    stage['base'] = {}
    for src in Path('vendor/base').glob('*/*.lsrk'):
        assert src.read_bytes() == Path('../../base/snapshot',latest,src.name).read_bytes()
        stage['base'][src.name] = latest
        shutil.copyfile(src,work/src.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    from stage import stage_records
    stage_records(work)
    source.write_text('\n'.join(Path(name).read_text() for name in Path('order').read_text().split()))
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
    tree = work/'oracle-tree'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    with (tree/'web/src/lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod census_oracle;\n')
    shutil.copyfile('oracle/harvest.rs', tree/'web/src/census_oracle.rs')
    fresh = work/'actual.tsv'
    fresh.unlink(missing_ok=True)
    output = run('cargo', 'test', '--offline', '--locked', '-p', 'exact-static-web', '--lib',
                 'census_oracle::harvest_web_census', '--', '--exact', cwd=tree,
                 env=dict(env, WEB_VECTORS=str(fresh)))
    assert '1 passed' in output
    if mode in ['harvest','oracle']:
        shutil.copyfile(fresh, vectors)
    assert fresh.read_bytes() == vectors.read_bytes(), 'oracle changed'
    stage['oracle_tests'] = 1


from replay import tests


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
    from seeds import faults
    stage['refused'] = faults(program,tail,work,run,laser)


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
    assert mode in ['check', 'k', 'bench', 'harvest', 'replay', 'oracle', 'build', 'quick', 'linked', 'vectors', 'verify']
    stage_sources()
    if mode in ['quick','linked']:
        from integration import integrate
        stage = report['rung3'] = dict(commands=[])
        return integrate(work,reference(),stage,run,clean,mode=='quick')
    if mode == "oracle": return harvest(reference())
    if mode == 'replay':
        return replay()
    build()
    if mode in ['build','verify']: return
    stage = report['rung2'] = dict(commands=[])
    if mode != 'k':
        rust = reference()
        if mode == 'bench':
            return bench(rust)
        harvest(rust)
    replay()
    print(stage)
    if mode == 'check':
        from integration import integrate
        stage = report['rung3'] = dict(commands=[])
        integrate(work,rust,stage,run,clean,False)


try:
    main()
except Exception as error:
    report['failures'].append(clean(repr(error)))
    raise
finally:
    if mode == 'linked':
        Path('integration.json').write_text(json.dumps(report, indent=2)+'\n')
    if mode == 'verify':
        Path('verified.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode in ['check','vectors']:
        Path('evidence.json').write_text(json.dumps(report, indent=2)+'\n')
