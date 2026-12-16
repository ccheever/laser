"""Keep every run local to Cargo's scratch tree, including the disposable overlay."""
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PLAN = ROOT.parent
sys.path.extend([str(PLAN), str(PLAN/'oracle')])
import parity_report
from replay import division, nan

LASER = os.environ['LASER']
TARGET = Path(os.environ['CARGO_TARGET_DIR']).resolve()
TARGET.mkdir(parents=True, exist_ok=True)
WORK = Path(tempfile.mkdtemp(dir=TARGET, prefix='region_cases_'))
os.environ['TMPDIR'] = str(WORK)
RUST = Path(os.environ.get('RUST_TREE', '.')).resolve()
version = subprocess.check_output([LASER, '--version'], text=True).strip()
pin = re.search(r'git=([0-9a-f]{40})', version)[1]
assert pin == os.environ.get('K_PIN', os.environ.get('LASER_PIN', pin))
evidence = dict(compiler=pin, laser=version, exact3=os.environ.get('EXACT3_PIN'),
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                host=platform.platform(), rungs={'1': [], '2': [], '3': []})


def clean(text):
    for old, new in [(WORK,'$BUILD'), (TARGET,'$CARGO_TARGET_DIR'), (PLAN,'$PLAN'),
                     (RUST,'$RUST_TREE'), (LASER,'$LASER')]:
        text = text.replace(str(old), new)
    return text


def run(rung, *args, cwd=WORK, seed=None, env=None):
    command = clean(shlex.join(list(map(str,args))))
    if command.startswith('rustc ') and '-Ldependency=' in command:
        command = re.sub(r'(-Ldependency=\S+ )+', '$CARGO_LIBRARY_PATHS ',command)
    row = dict(command=command, cwd=clean(str(cwd)))
    if seed:
        row.update(seed=seed)
    evidence['rungs'][str(rung)].append(row)
    print(command[:118], flush=True)
    proc = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    row['exit'] = proc.returncode
    out = proc.stdout
    lean = re.search(r'(\d+)/(\d+) sites Lean-certified|(\d+)/(\d+) CheckIr sites approved by Lean|LEAN (\d+)/(\d+)',out)
    if lean:
        ok, total = [int(x) for x in lean.groups() if x]
        row.update(lean_approved=ok, lean_residual=total-ok)
    if args[:2] == (LASER, 'test'):
        passed, total = parity_report.counts(out, proc.returncode, cwd, args[2])
        report = json.loads(out)
        assert report['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot']
        assert not report['fuel_exhausted']
        row.update(passed=passed, tests=total, arms=report['arms'])
        if seed:
            assert proc.returncode == 1 and passed < total, seed
            row.update(mutation_refused=True, failed=[f['test'] for f in report['failures']])
            return out
    if proc.returncode:
        (WORK/'failure.log').write_text(out)
        row['error'] = clean(out[-1800:])
        raise RuntimeError(row['error'])
    if '--lean' in args and '--owner' not in args and not lean:
        raise ValueError('missing Lean counts')
    return out


def artifacts():
    log = run(2, 'cargo','test','--offline','--locked','--release','--no-run',
              '--message-format=json-render-diagnostics','-p','exact-core-plan','--test','expressions',cwd=RUST)
    files = [Path(f) for line in log.splitlines() if line.startswith('{')
             for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    flags = []
    for name in ['contract','exact_core','exact_core_link','exact_core_plan','exact_core_eval','exact_plan']:
        path, = [p for p in files if re.fullmatch('lib'+name+'(-[a-f0-9]+)?.rlib',p.name)]
        flags.extend(['--extern', f'{name}={path}'])
    return flags + sorted({f'-Ldependency={p.parent}' for p in files})


def harvest(flags):
    cases = (RUST/'engine/core-plan/tests/expressions.rs').read_text()
    sources = re.findall(r'let source = r#"(.*?)"#;',cases,re.S)
    assert len(sources)==4
    (WORK/'division.contract').write_text(sources[-1])
    shutil.copy(ROOT/'oracle/division.rs', WORK)
    run(2,'rustc','--edition=2024','-O',*flags,'division.rs','-o','division')
    data = run(2,'./division')
    (WORK/'division.tsv').write_text(data)
    return data


def suite(stem, source, seeds):
    path = stem+'.lsrk'
    (WORK/path).write_text(source)
    run(1,LASER,'verify',path,'--lean')
    run(2,*parity_report.command(LASER,path))
    count = evidence['rungs']['2'][-1]['tests']
    run(1,LASER,'build',path,'--release','--lean','--target=wasm32','--wasm-ld-arg',
        '-zstack-size=1048576','-o',stem+'.wasm')
    out = run(2,'node',PLAN/'oracle/wasm.js',stem+'.wasm','--suite',path,str(count))
    assert f'wasm replay {count}/{count} passed' in out
    evidence['rungs']['2'][-1].update(passed=count)
    for seed, old, new in seeds:
        assert source.count(old)==1, old
        fault = stem+'_'+seed+'.lsrk'
        (WORK/fault).write_text(source.replace(old,new))
        run(2,*parity_report.command(LASER,fault),seed=seed)


def benchmark(flags):
    source = nan((ROOT/'oracle/nan.tsv').read_text()).split('fn cp_region_cases_nan(')[0]
    (WORK/'held.lsrk').write_text(source)
    run(1,LASER,'build','held.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libheld.a')
    shutil.copy(ROOT/'oracle/nan.rs',WORK)
    run(2,'rustc','--edition=2024','-O',*flags,'--cfg','bench','nan.rs','-L','abi','-lstatic=held','-o','bench')
    data = run(2,'./bench')
    print('retained number bits: pair words buffer_bytes_per_arm rust_ns k_ns')
    print(data)
    evidence['benchmark'] = dict(workload='retained number bits',units='ns',
        columns=['pair','words','buffer_bytes_per_arm','rust_ns','k_ns'],
        samples=[list(map(int,line.split())) for line in data.splitlines()])
    assert len(evidence['benchmark']['samples'])==9


def main(mode):
    expected = ROOT/'oracle/division.tsv'
    numbers = ROOT/'oracle/nan.tsv'
    if mode not in ('build','vectors'):
        assert os.environ['RUST_TREE'] and evidence['exact3'] and evidence['rustc'].startswith('rustc 1.100.1 ')
        flags = artifacts()
        if mode == 'bench':
            return benchmark(flags)
        data = harvest(flags)
        if data != expected.read_text():
            raise ValueError('division vectors changed')
        shutil.copy(ROOT/'oracle/nan.rs',WORK)
        run(2,'rustc','--edition=2024','-O',*flags,'nan.rs','-o','nan')
        if run(2,'./nan') != numbers.read_text():
            raise ValueError('number vectors changed')
    data = expected.read_text()
    evidence['division_turns'] = len(data.splitlines())-1
    evidence['retained_numbers'] = len(numbers.read_text().splitlines())
    suite('division',division(data), [
        ('accept_nonfinite','if not cp_session_finite(result):','if false:'),
        ('skip_commit','if derived!=0: return derived','if derived!=0: return derived\n\tif derived==0: return 0'),
        ('skip_action','let result=cp_session_derive_turn','let result:u32=0 // cp_session_derive_turn'),
    ])

    suite('nan',nan(numbers.read_text()),[
        ('wrong_boundary','(bits&CE_ABS)>CE_INF','(bits&CE_ABS)>=CE_INF'),
        ('lose_sign','return bits','return bits&CE_ABS'),
    ])


def execute(mode):
    main(mode)
    if mode=='bench':
        return
    import gate
    gate.portable(suite,evidence)
    if mode!='vectors':
        gate.build(WORK,run,LASER)
    if mode=='check':
        gate.compare(WORK,RUST,TARGET,run,clean,evidence)


if __name__ == '__main__':
    mode, = sys.argv[1:] or ['check']
    assert mode in ('check','build','bench','vectors')
    try:
        execute(mode)
    except Exception as error:
        evidence['failure'] = clean(str(error))
        print('Scratch retained at',WORK)
        raise
    else:
        shutil.rmtree(WORK)
    finally:
        output = 'evidence.json' if mode=='check' else mode+'-evidence.json'
        (ROOT/output).write_text(json.dumps(evidence,indent=2)+'\n')
