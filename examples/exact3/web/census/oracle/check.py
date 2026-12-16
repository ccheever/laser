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
    if not reject and p.returncode:
        (work/'failed-command.log').write_text(clean(label+'\n'+p.stdout+p.stderr))
    if bool(p.returncode) != reject:
        raise RuntimeError(clean(label+'\n'+p.stdout[:1200]+p.stdout[-2500:]+p.stderr[-5000:]))
    return p.stdout+p.stderr if reject else p.stdout


def stage_sources():
    latest = max(p.name for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    stage['base'] = {}
    for src in Path('vendor/base').glob('*/*.lsrk'):
        assert src.read_bytes() == Path('../../base/snapshot',latest,src.name).read_bytes()
        stage['base'][src.name] = latest
        print(src.name,'matches snapshot',latest,flush=True)
        shutil.copyfile(src,work/src.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    from stage import stage_records, program_text
    source.write_text(program_text())
    stage_records(work,source.read_text())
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
    run('rustc','--edition=2021','-O','../../kernel/style/oracle/debug_data.rs','-o',work/'debug_data')
    ranges=run(work/'debug_data')
    vendor=Path('vendor/census_debug.lsrk').read_text()
    assert ranges.startswith('// Half-open intervals') and vendor.count(ranges)==1
    stage['debug_table_sha256']=hashlib.sha256(ranges.encode()).hexdigest()
    return rust


def harvest(rust):
    tree = work/'oracle-tree'
    from scratch import refresh
    refresh(rust,tree)
    from diagnostic_probe import install, entries
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','census_native',
        '-L','native='+str(work),'-l','static=webcensus',install(work),'-o',work/'libcensus_native.rlib')
    build = (rust/'web/build.rs').read_text()
    (tree/'web/build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WEB_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libcensus_native.rlib",env!("WEB_LIB_DIR"));'''))
    shutil.copyfile(rust/'web/src/lib.rs',tree/'web/src/lib.rs')
    with (tree/'web/src/lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] extern crate census_native;\n')
        f.write('\n#[cfg(test)] mod census_issue;\n')
    shutil.copyfile(rust/'web/src/census.rs',tree/'web/src/census.rs')
    with (tree/'web/src/census.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path = "census_oracle.rs"] mod census_oracle;\n')
    (tree/'web/src/census_issue.rs').write_text(Path('oracle/adapter/issue.rs').read_text().replace('crate::web_k','crate::census_native'))
    (tree/'web/src/census_oracle.rs').write_text(Path('oracle/harvest.rs').read_text()+'\n'+Path('oracle/diagnostic_oracle.rs').read_text()+'\n'+Path('oracle/controls.rs').read_text())
    fresh = work/'actual.tsv'
    fresh.unlink(missing_ok=True)
    guard = [sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform.startswith('linux') else []
    output = run(*guard,'cargo', 'test', '--offline', '--locked', '-p', 'exact-static-web', '--lib',
                 'census::census_oracle::harvest_web_census', '--', '--exact','--nocapture', cwd=tree,
                 env=dict(env, WEB_LIB_DIR=str(work), WEB_VECTORS=str(fresh)))
    assert '1 passed' in output
    canonical = fresh.read_bytes().replace(b'\t\n', b'\t-\n')
    if mode == 'harvest':
        vectors.write_bytes(canonical)
    assert canonical == vectors.read_bytes(), 'oracle changed'
    names=entries(work)
    detected=int(re.search(r'binding_controls (\d+)',output)[1])
    assert detected==len(names)*3
    stage['binding_controls']=dict(names=names,detected=detected,
        modes=['skip','default after K','replay verified answer without forwarding'])
    stage['vectors_sha256']=hashlib.sha256(canonical).hexdigest()
    assert 'diagnostic_capacity ok' in output
    stage['oracle_tests'] = 1
    generated = dict(re.findall(r'census_generated (\w+) (\d+)',output))
    assert set(generated) == {'delta','entries','events','data','record','site','line','source_index','compile_refusal','warning','issue','change','unmapped','apply','active_message','hatch_message','compiler','account_location','quoted','heads'}
    stage['generated'] = {name:int(n) for name,n in generated.items()}
    assert min(stage['generated'].values()) >= 1_000_000
    assert stage['generated']['quoted'] == 0x110000-0x800


from replay import tests


def replay():
    program = source.read_text()
    tail = tests()
    src = work/'replay.lsrk'
    src.write_text(program+'\n'+tail)
    data = json.loads(run(laser, 'test', src, '--native-timeout-ms', '3600000', '--json'))
    assert data['ok'] and data['passed'] == tail.count('pub fn test_web_')
    assert [(x['path'],x['status']) for x in data['entries']]==[(str(src),'complete')]
    assert data['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
    stage.update(passed=data['passed'], arms=data['arms'], vectors=len(vectors.read_text().splitlines()))
    wasm = work/'replay.wasm'
    run(laser, 'build', src, '--target=wasm32', '--release', '--lean', '-o', wasm)
    from replay import claim_tests
    stage['facts_view_fixtures'] = claim_tests().count('pub fn test_web_')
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
        if sys.platform == 'darwin':
            args = ['/usr/bin/time', '-l', work/'bench', arm]
            stage['commands'].append(clean(shlex.join(list(map(str,args)))))
            result = subprocess.run(args,capture_output=True,text=True,check=True)
            ns = result.stdout
            peak = int(re.search(r'(\d+)\s+maximum resident set size',result.stderr)[1])//1024
        else:
            ns = run('/usr/bin/time', '-o', rss, '-f', '%M', work/'bench', arm)
            peak = int(rss.read_text())
        sample = dict(arm=arm, ns=int(ns), peak_kib=peak)
        samples.append(sample)
        print(sample)
    baseline=dict(report,workload='one_handler', calls=1000000, samples=samples)
    Path('baseline.json').write_text(json.dumps(baseline, indent=2)+'\n')


def limits(rust):
    from install import install
    folder=work/'limits'
    folder.mkdir(exist_ok=True)
    for stem in ['admission','census','lib']:
        shutil.copyfile(rust/'web/src'/(stem+'.rs'),folder/(stem+'.rs'))
    install(folder/'admission.rs',folder/'census.rs')
    def method(src):
        return re.search(r'pub\(crate\) fn record_url_write\(.*?\n    }',src.read_text(),re.S)[0]
    methods=folder/'methods.rs'
    methods.write_text('impl Counters {\n'+method(rust/'web/src/census.rs')+'\n'+
        method(folder/'census.rs').replace('record_url_write','adapter')+'\n}\n')
    stage['overflow']=[]
    for checks,debug in [('yes','no'),('no','yes')]:
        exe=folder/'overflow'
        run('rustc','--edition=2021','-C','overflow-checks='+checks,'-C','debug-assertions='+debug,
            'oracle/overflow.rs','-L',work,'-lstatic=webcensus','-o',exe,
            env=dict(env,WORK_METHODS=str(methods),BINDINGS=str(work/'webcensus.rs')))
        cases,panics=map(int,run(exe).split())
        assert cases>0 and bool(panics)==(checks=='yes')
        stage['overflow'].append(dict(overflow_checks=checks,debug_assertions=debug,cases=cases,panics=panics))
    run('rustc','--edition=2021','-O','oracle/scale.rs','-L',work,'-lstatic=webcensus','-o',folder/'scale',
        env=dict(env,BINDINGS=str(work/'webcensus.rs')))
    stage['scale']=[]
    for row in run(folder/'scale').splitlines():
        n,desc,size,ns=row.split()
        stage['scale'].append(dict(keys=int(n),descending=desc=='true',bytes=int(size),finish_ns=int(ns)))
    assert max(row['keys'] for row in stage['scale'] if row['descending'])>=1_000_000


def main():
    global stage, audit, log
    assert mode in ['check','k','bench','harvest','vectors','verify']
    stage_sources()
    build()
    if mode == 'verify':
        return
    stage = report['rung2'] = dict(commands=[])
    audit = None
    try:
        compare()
    except Exception as error:
        report['failures'].append(clean(repr(error)))
        print(report['failures'][-1],flush=True)
    finally:
        if audit is not None:
            status = audit.wait()
            log.close()
            results = work/'audit/counts.json'
            if results.exists():
                report['rung2']['kmutate'] = json.loads(results.read_text())
                from hashlib import sha256
                prior = json.loads(Path('oracle/prior-mutations.json').read_text())
                carried = {k:v for k,v in prior.items() if k not in report['rung2']['kmutate']}
                assert all(sha256(Path(k).read_bytes()).hexdigest()==v['sha256'] for k,v in carried.items())
                report['rung2']['prior_kmutate'] = carried
                if not status:
                    assert set(carried)|set(report['rung2']['kmutate']) == {f for f in Path('order').read_text().split() if not f.startswith('vendor/')}
            if status:
                report['failures'].append(clean((work/'mutation.log').read_text()[-2500:]))
                raise RuntimeError('Mutation audit failed')

def compare():
    global stage, audit, log
    if mode != 'k':
        rust = reference()
        if mode == 'bench':
            return bench(rust)
        if mode == 'check':
            bench(rust)
        else:
            harvest(rust)
    replay()
    print('Passed',stage['passed'],'including',stage['vectors'],'oracle comparisons')
    if mode == 'check':
        limits(rust)
        run(sys.executable,'-B','oracle/recheck.py')
        stage['rechecked'] = json.loads((work/'tmp/rechecks.json').read_text())
        (work/'before-rust.json').write_text(json.dumps(report,indent=2)+'\n')
        harvest(rust)
        (work/'before-integration.json').write_text(json.dumps(report,indent=2)+'\n')
        log = (work/'mutation.log').open('w')
        audit = subprocess.Popen([sys.executable,'-B','oracle/audit.py'],stdout=log,stderr=subprocess.STDOUT)
        from integration import integrate
        stage = report['rung3'] = dict(commands=[])
        try:
            integrate(work,rust,stage,run,clean)
        except Exception as error:
            report['failures'].append(clean(repr(error)))


try:
    main()
    if report['failures']:
        sys.exit(1)
except Exception as error:
    report['failures'].append(clean(repr(error)))
    raise
finally:
    dest = Path('evidence.json') if mode == 'check' else work/(mode+'.json')
    dest.write_text(json.dumps(report, indent=2)+'\n')
