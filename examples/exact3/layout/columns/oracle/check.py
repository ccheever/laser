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

s = Path(os.environ.get('TMPDIR', os.environ['CARGO_TARGET_DIR'])).resolve()
laser = os.environ['LASER']
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
e = dict(host=platform.platform(), rung1={}, rung2={}, rung3={})
portable = ['vendor/layout/api/shared', 'vendor/layout/unit/lib',
            'vendor/layout/api/core/budget', 'vendor/layout/api/core/types',
            'vendor/layout/api/graph/lifetime', 'vendor/layout/api/graph/values', 'vendor/layout/api/lengths/percentage',
            'vendor/base/libm/integral', 'vendor/layout/block/shared',
            'vendor/layout/block/geometry/geometry', 'vendor/layout/block/geometry/metrics',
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
    # Select whole declarations from the frozen producer sources. The
    # remainder uses unrelated style, table and sizing services.
    def source(name):
        text = Path(name+'.lsrk').read_text()
        if name == 'vendor/layout/block/shared':
            return text[text.index('pub record LbMetrics:'):].split('\n\n', 1)[0]
        if name == 'vendor/layout/block/geometry/geometry':
            return text[:text.index('fn lb_join(')]
        if name == 'vendor/layout/block/geometry/metrics':
            return (text[text.index('fn lb_flag('):text.index('fn lb_column_content(')] +
                    text[text.index('fn lb_clamp_size('):text.index('fn lb_metrics_inner(')])
        return text
    text = '\n'.join(source(x) for x in files)
    if 'vendor/base/fields' in files:
        text = text.replace('from "fields.lsrk" import BaseCursor', '')
    return text


def provenance():
    binary = Path(shutil.which(laser)).resolve()
    src = Path(os.environ.get('LASER_SOURCE', binary.parent))
    pin = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
    if pin:
        e['compiler_pin'] = pin
        e['compiler_source'] = 'K_PIN or LASER_PIN'
    else:
        e['compiler_pin'] = run(1, 'git', 'rev-parse', 'HEAD', cwd=src).strip()
        e['compiler_source'] = 'LASER_SOURCE or directory of resolved LASER'
    e['rustc'] = run(2, 'rustc', '--version', cwd=rust).strip()
    if (rust/'.git').exists():
        e['rust_pin'] = run(2, 'git', 'rev-parse', 'HEAD', cwd=rust).strip()
    else:
        e['rust_pin'] = os.environ.get('EXACT3_PIN')


def build():
    # The producer checks imports, the complete libm group and its license.
    report = run(1, 'python3', '-B', '../../base/refresh.py', 'vendor/base', cwd=Path.cwd())
    report = report.replace(str(Path.cwd())+'/', '')
    print(report, end='')
    e['rung1']['base'] = report.splitlines()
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
    run(2, os.environ.get('CC', 'clang'), '-c', Path('oracle/peak.c').resolve(), '-o', 'peak.o')
    run(2, 'rustc', *opts, '-Lnative='+str(s), '-lstatic=columns', '-Clink-arg='+str(s/'peak.o'),
        Path('oracle/bench.rs').resolve(), '-o', s/'bench', cwd=rust)
    records = dict(host=e['host'], compiler_pin=e['compiler_pin'], rustc=e['rustc'], workload='64-child intrinsic admission',
                   frames=40000, samples=[])
    print(records['workload'])
    for i in range(7):
        sample = {}
        for lang in (['k', 'rust'] if i%2 else ['rust', 'k']):
            ns, rss, steps = map(int, run(2, s/'bench', lang).split())
            assert steps == 2560000
            sample[lang] = dict(ns=ns, peak_rss_kib=rss)
        print(sample)
        records['samples'].append(sample)
    (s/'bench.json').write_text(json.dumps(records, indent=2)+'\n')


def floors():
    os.environ['COLUMNS_BINDINGS'] = str(s/'columns.rs')
    run(2, 'cargo', 'rustc', '--offline', '--locked', '--release',
        '--manifest-path', Path('oracle/Cargo.toml').resolve(), '--',
        '-Lnative='+str(s), '-lstatic=columns')
    exe = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'release/columns-floor'
    samples, nans, different, ulp = map(int, run(2, exe).split())
    assert samples and nans
    return dict(libm_exact=samples, nan_class=nans, platform_different=different, max_ulp=ulp)


def differential(body):
    e['rung2']['floor'] = floors()
    print('floor', e['rung2']['floor'])
    opts = libraries(run, rust, True)
    run(2, 'rustc', *opts, Path('oracle/trace.rs').resolve(), '-o', s/'trace', cwd=rust)
    rows = run(2, s/'trace')
    assert rows == Path('oracle/admission.txt').read_text()
    e['rung2']['visits'] = len(rows.splitlines())
    from gaps import gap_test
    output, rows_tested, wide, pushed = gap_test(run, s, rust, opts, laser, joined(portable))
    gap = json.loads(output)
    print('gap sums', gap)
    assert gap['ok'] and gap['passed'] == (rows_tested+1023)//1024 and len(gap['arms']) == 3
    e['rung2'].update(gap_groups=gap['passed'], gap_sums=rows_tested*3, pushed_bounds=pushed)
    # Keep arenas local to this call. The native session owner has a separate ABI.
    witness = 'fn test_lc_pushed_before_resume()'
    wasm = body+'\n'+joined(['oracle/transitions']).replace(witness, '@export_abi\n'+witness)
    wasm += '\n@export_abi\n'+replay(rows).replace('pub fn', 'fn')
    (s/'portable.lsrk').write_text(wasm)
    run(1, laser, 'build', 'portable.lsrk', '--target=wasm32', '--release',
        '--lean', '-o', 'portable.wasm')
    e['rung1']['portable'] = run(1, 'node', Path('oracle/wasm.js').resolve(),
                                'portable.wasm').strip()
    observed = harvest(run, s, rust, 'observed')
    digest = hashlib.sha256()
    with lzma.open('oracle/vectors.xz') as vectors:
        while chunk := vectors.read(1024 * 1024):
            digest.update(chunk)
    assert digest.hexdigest() == observed['sha256']
    e['rung2']['stock'] = observed
    code, names = tests(s/'observed')
    e['rung2']['bounded_frames'] = len(names)
    e['rung2']['wide_gap_examples'] = wide
    private = joined(['oracle/replay', 'oracle/private', 'oracle/transitions'])
    e['rung2']['private_tests'] = private.count('fn test_lc_')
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
        e['rung2']['resume'] = json.loads((s.parent/'columns-probe/codec.json').read_text())
        from bypass import bypass
        e['rung3']['bypasses'] = bypass(run, s, rust, libraries(run, rust, False))
        print('bypasses', e['rung3']['bypasses'])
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
