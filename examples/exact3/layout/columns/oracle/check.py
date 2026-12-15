"""Build without the Rust tree, then harvest, replay, mutate and integrate."""
from pathlib import Path
import hashlib
import json
import lzma
import os
import platform
import shlex
import shutil
import subprocess
import sys

from admit import replay
from harvest import libraries, harvest
from integration import install, suite
from replay import tests
from seeds import SEEDS

s = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
e = dict(host=platform.platform(), rung1={}, rung2={}, rung3={})
portable = ['vendor/layout/api/shared', 'vendor/layout/unit/lib',
            'vendor/layout/api/core/budget', 'vendor/layout/api/core/types',
            'vendor/layout/api/graph/lifetime', 'vendor/layout/api/graph/values', 'vendor/layout/api/lengths/percentage',
            'tracks', 'types', 'lib', 'intrinsic']
modules = ['vendor/base/fields', 'vendor/base/cursor'] + portable + ['tree', 'input', 'record', 'edges', 'scope', 'scan', 'pieces',
                      'cut', 'balance', 'positioned_flow', 'frame']


def run(r, *args, cwd=s, fail=False, **kw):
    cmd = shlex.join(map(str, args))
    for src, var in [(laser, '$LASER'), (s, '$TMPDIR'), (rust, '$RUST_TREE'),
                     (s.parent, '$CARGO_TARGET_DIR'), (Path.cwd(), '$CRATE')]:
        cmd = cmd.replace(str(src), var)
    e['rung'+str(r)].setdefault('commands', []).append(cmd)
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, text=True, **kw)
    if fail is not None and bool(p.returncode) != fail:
        raise RuntimeError(cmd+'\n'+p.stdout[-3000:])
    return p.stdout


def joined(files):
    text = '\n'.join(Path(x+'.lsrk').read_text() for x in files)
    if 'vendor/base/fields' in files:
        text = text.replace('from "fields.lsrk" import BaseCursor', '')
    return text


def provenance():
    binary = Path(shutil.which(laser)).resolve()
    src = Path(os.environ.get('LASER_SOURCE', binary.parent))
    e['compiler_pin'] = run(1, 'git', 'rev-parse', 'HEAD', cwd=src).strip()
    e['compiler_source'] = 'LASER_SOURCE or directory of resolved LASER'
    e['rustc'] = run(2, 'rustc', '--version', cwd=rust).strip()
    if (rust/'.git').exists():
        e['rust_pin'] = run(2, 'git', 'rev-parse', 'HEAD', cwd=rust).strip()
    else:
        e['rust_pin'] = os.environ.get('EXACT3_PIN')


def build():
    body = joined(modules)
    (s/'columns.lsrk').write_text(body+'\n'+joined(['owner']))
    v = json.loads(run(1, laser, 'verify', 'columns.lsrk', '--lean', '--json'))
    assert v['ok'] and v['lean_certify_ok']
    approved = v['lean_approved_sites']
    e['rung1'].update(approved=approved, residual=v['lean_total_sites']-approved)
    e['rung1']['owner_source_sha256'] = hashlib.sha256((s/'columns.lsrk').read_bytes()).hexdigest()
    msg = run(1, laser, 'build', 'columns.lsrk', '--lean', '--release',
              '--owner', 'LcSolver', '--emit-abi', '.', '--static-lib', 'libcolumns.a')
    print(msg.splitlines()[0])
    e['rung1']['owner'] = msg.splitlines()[0]
    return body


def bench():
    opts = libraries(run, rust, True)
    os.environ['COLUMNS_BINDINGS'] = str(s/'columns.rs')
    run(2, 'rustc', *opts, '-Lnative='+str(s), '-lstatic=columns',
        Path('oracle/bench.rs').resolve(), '-o', s/'bench', cwd=rust)
    records = dict(host=e['host'], workload='64-child intrinsic admission',
                   frames=40000, samples=[])
    print(records['workload'])
    for i in range(7):
        sample = {}
        for lang in (['k', 'rust'] if i%2 else ['rust', 'k']):
            # wait4 reports bytes on macOS and KiB on Linux.
            with subprocess.Popen([s/'bench', lang], cwd=s, stdout=subprocess.PIPE,
                                  text=True) as proc:
                _, status, usage = os.wait4(proc.pid, 0)
                proc.returncode = os.waitstatus_to_exitcode(status)
                assert proc.returncode == 0
                ns, steps = map(int, proc.stdout.read().split())
                rss = usage.ru_maxrss // (1024 if sys.platform == 'darwin' else 1)
            assert steps == 2560000
            sample[lang] = dict(ns=ns, peak_rss_kib=rss)
        print(sample)
        records['samples'].append(sample)
    (s/'bench.json').write_text(json.dumps(records, indent=2)+'\n')


def differential(body):
    opts = libraries(run, rust, True)
    run(2, 'rustc', *opts, Path('oracle/trace.rs').resolve(), '-o', s/'trace', cwd=rust)
    rows = run(2, s/'trace')
    assert rows == Path('oracle/admission.txt').read_text()
    e['rung2']['visits'] = len(rows.splitlines())
    from gaps import gap_test
    gap = json.loads(gap_test(run, s, rust, opts, laser, joined(portable)))
    print('gap sums', gap)
    assert gap['ok'] and gap['passed'] == 111 and len(gap['arms']) == 3
    e['rung2'].update(gap_groups=gap['passed'], gap_sums=8*345*41*3)
    wasm = joined(portable)+'\n@export_abi\n'+replay(rows).replace('pub fn', 'fn')
    (s/'portable.lsrk').write_text(wasm)
    run(1, laser, 'build', 'portable.lsrk', '--target=wasm32', '--release',
        '--lean', '-o', 'portable.wasm')
    e['rung1']['portable'] = run(1, 'node', Path('oracle/wasm.js').resolve(),
                                'portable.wasm').strip()
    observed = harvest(run, s, rust, 'observed')
    with lzma.open('oracle/vectors.xz') as vectors:
        assert hashlib.file_digest(vectors, 'sha256').hexdigest() == observed['sha256']
    e['rung2']['stock'] = observed
    code, names = tests(s/'observed')
    e['rung2']['bounded_frames'] = len(names)
    private = joined(['oracle/replay', 'oracle/private'])
    source = body+'\n'+private+'\n'+replay(rows)+'\n'+code
    (s/'test.lsrk').write_text(source)
    result = json.loads(run(2, laser, 'test', 'test.lsrk', '--json'))
    print(result)
    assert result['ok'] and result['passed'] == len(names)+1+private.count('fn test_lc_') and len(result['arms']) == 3
    from refusals import check_exits
    exits = check_exits(run, s, laser, body)
    print('diagnostic substitutions', exits)
    e['rung2']['layout_refusals'] = exits
    e['rung2']['all_three_builds'] = result['passed'] + gap['passed'] + exits['tested']
    e['rung2'].update({k:result[k] for k in ['passed', 'failed', 'arms']})
    rejected = {}
    e['rung2']['mutation_failures'] = rejected
    for name, (before, after) in SEEDS.items():
        assert source.count(before) == 1, name
        path = 'fault_'+name+'.lsrk'
        (s/path).write_text(source.replace(before, after))
        result = json.loads(run(2, laser, 'test', path, '--json', fail=True))
        assert result['failed'] > 0 and result['arms'] == e['rung2']['arms']
        rejected[name] = result['failed']
        print(name, result['failed'])
    return observed


def main():
    body = build()
    if sys.argv[1:] == ['build']:
        return
    provenance()
    if sys.argv[1:] == ['bench']:
        return bench()
    if sys.argv[1:]:
        raise SystemExit('usage: ./check.sh [build|bench]')
    try:
        stock = differential(body)
        e['rung3']['overlay_target'] = '$TMPDIR/bridge-target'
        for mode in ('prepare', 'cover'):
            out = run(3, 'python3', '-B', 'oracle/probe.py', mode, 'owner', cwd=Path.cwd())
        print(out.splitlines()[-1])
        hits = (s.parent/'columns-probe/hits').read_text().splitlines()
        e['rung3']['native_probe'] = dict(bodies=len(hits), entered=hits)
        work = install(s, rust)
        actual = harvest(run, s, work, 'actual')
        e['rung2']['native_owner'] = actual
        assert stock == actual
        for name in ['exact-layout-columns', 'exact-layout-block']:
            e['rung3'][name] = suite(run, s, work, name, name == 'exact-layout-columns')
        from hourly import compare
        e['supplemental_block_hourly'] = compare(run, s, rust, work)
    except Exception as err:
        e['failure'] = str(err)
        raise
    finally:
        (s/'evidence.json').write_text(json.dumps(e, indent=2)+'\n')


if __name__ == '__main__':
    main()
