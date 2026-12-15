"""Build a joined K store and exercise it against the pinned Rust crate."""
import csv
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import statistics
import struct
import subprocess
import sys
from pathlib import Path
from base.harvest import prepare
from owners import check_owner
from adapter.integrate import integrated

lane = Path(os.environ['LANE_ROOT'])
scratch = lane / 'scratch'
work = scratch / 'store-check'
laser = os.environ['LASER']
bin_dir = scratch / 'bin'
bin_dir.mkdir(exist_ok=True)
if not (bin_dir / 'ar').exists():
    (bin_dir / 'ar').symlink_to(shutil.which('llvm-ar'))
os.environ['PATH'] = str(bin_dir) + ':' + os.environ['PATH']
cargo = ['--manifest-path', 'oracle/Cargo.toml', '--locked', '--offline']
oracle = Path('oracle/base')
report = dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              compiler_pin=(Path(os.environ['KPORT']) / 'compiler-pin').read_text().strip(),
              host=platform.platform(), command='./check.sh', failures=[])
steps = {}
phase = 'setup'


def run(*args, reject=False, cwd=None):
    cmd = shlex.join(list(map(str, args))).replace(laser, '$LASER').replace(str(lane), '$LANE_ROOT')
    if cwd:
        cmd = 'cd ' + str(cwd).replace(str(lane), '$LANE_ROOT') + ' && ' + cmd
    steps.setdefault(phase, []).append(cmd)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=cwd)
    if (p.returncode == 0) == reject:
        raise RuntimeError(cmd + '\n' + p.stdout)
    return p.stdout


def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()


def join(paths):
    return '\n'.join(Path(path).read_text() for path in paths)


def generate(csv_text):
    vectors = {}
    for key, *words in csv.reader(csv_text.splitlines()):
        vectors.setdefault(key, []).append(struct.pack('<' + 'I' * len(words), *map(int, words)))
    tests = {}
    for key, rows in vectors.items():
        assert key=='walk' or len(set(map(len, rows))) == 1
        payload = ''.join('\\x%02x' % byte for byte in b''.join(rows))
        tests[key] = (f'@export_abi\npub fn test_gs_{key}() -> bool:\n'
                      f'\treturn gs_replay_{key}(b"{payload}")\n')
    return tests, {k: len(rows) for k, rows in vectors.items()}


def verify(src, target):
    raw = run(laser, 'verify', src, '--target='+target, '--lean', '--json')
    (work / (src.stem + '-' + target + '.json')).write_text(raw)
    proof = json.loads(raw)
    assert proof['ok'] and proof['lean_certify_ok']
    a, n = proof['lean_approved_sites'], proof['lean_total_sites']
    return dict(approved=a, residual=n-a, functions=proof['total_fns'])


def build(src):
    out = run(laser, 'build', src, '--release', '--lean', '--emit-abi', work/'abi',
              '--static-lib', work/'libgs.a', '--json')
    assert json.loads(out)['ok']
    os.environ['STORE_BINDINGS'] = str(work/'abi/store.rs')


def benchmark():
    run('cargo', 'rustc', *cargo, '--release', '--bin', 'rounded-bench', '--',
        '-L', 'native='+str(work), '-l', 'static=gs')
    exe = Path(os.environ['CARGO_TARGET_DIR'])/'release/rounded-bench'
    rows = run(exe, 'pair')
    print('rust_ns,k_ns,rust_repeat_ns,checksum\n' + rows)
    pairs = [list(map(int, row.split(','))) for row in rows.splitlines()]
    rss = {}
    for mode in ('rust', 'k'):
        raw = run('/usr/bin/time', '-l', exe, mode)
        rss[mode] = int(re.search(r'(\d+)\s+maximum resident set size', raw)[1])
    med = statistics.median
    result = dict(workload='one million finite rounded keys compared to zero',
                  order='K first on even pairs, after two warmups',
                  columns=['rust_ns', 'k_ns', 'rust_repeat_ns', 'checksum'], samples=pairs,
                  paired_percent=round(100*med(k/r-1 for r,k,_,_ in pairs), 2),
                  control_percent=round(100*med(c/r-1 for r,_,c,_ in pairs), 2),
                  peak_rss_bytes=rss, commands=steps)
    Path('bench.json').write_text(json.dumps(result, indent=2)+'\n')
    print(result['paired_percent'], result['control_percent'], rss)


def check(bench):
    global phase
    if work.exists():
        shutil.rmtree(work)
    work.mkdir()
    src = work / 'store.lsrk'
    production = join(["vendor/data/text.lsrk", "vendor/data/digest.lsrk",
                       "vendor/data/codec.lsrk", "vendor/data/refusal.lsrk", "types.lsrk",
                       *sorted(Path("base").glob("*.lsrk")),
                       "holds/refusal.lsrk", "store/allocator.lsrk", "save/staged.lsrk", "marks/words.lsrk",
                       "save/column_codec.lsrk", "query/mask.lsrk", "query/dense.lsrk",
                       "paged/directory.lsrk", "paged/cursor.lsrk"])
    src.write_text(production)
    if bench:
        phase = 'bench'
        build(src)
        benchmark()
        return
    report['source_sha256'] = digest(production)
    phase = 'oracle'
    os.environ['PAGE_VECTORS'] = str(work/'page.csv')
    os.environ['HOLD_VECTORS'] = str(work/'holds.csv')
    prepare(lane, work)
    raw = run('cargo', 'run', *cargo, '--quiet', '--bin', 'store-vectors')
    (work/'vectors.csv').write_text(raw)
    assert raw == (oracle/'vectors.csv').read_text(), 'Rust answers differ from stored vectors'
    tests, counts = generate(raw)
    replay = join([oracle/'replay.lsrk', 'oracle/life/replay.lsrk', 'oracle/query/replay.lsrk', 'oracle/holds/advice.lsrk',
                   'oracle/save/replay.lsrk', 'oracle/paged/replay.lsrk'])
    suite = work / 'replay.lsrk'
    suite.write_text(production + '\n' + replay + '\n' + '\n'.join(tests.values()))
    phase = 'rung2'
    passed = json.loads(run(laser, 'test', suite, '--json'))
    assert passed['ok'] and passed['passed'] == len(tests)
    r2 = report['rung2'] = dict(vectors=counts, sha256=digest(raw), tests=passed['passed'],
                                arms=passed['arms'], rejected=[])
    print('Replay', counts, passed['arms'], flush=True)
    for line in (oracle/'mutations.tsv').read_text().splitlines():
        key, name, old, new = line.split('\t')
        assert production.count(old) == 1, old
        mutant = work / (name+'.lsrk')
        # Keep the entire production join. Recompile just the replay entry
        # under mutation plus the shared test helpers.
        entries = re.split(r'(?=^fn )', replay, flags=re.M)
        selected = ''.join(e for e in entries if not e.startswith('fn gs_replay_')
                           or e.startswith('fn gs_replay_' + key + '('))
        mutant.write_text(production.replace(old, new) + '\n' + selected + '\n' + tests[key])
        verdict = json.loads(run(laser, 'test', mutant, '--json', reject=True))
        assert verdict['failed'] == 1 and not verdict['ok'], verdict
        r2['rejected'].append(name)
    phase = 'rung1'
    report['rung1'] = dict(native64=verify(src, 'native64'), wasm32=verify(src, 'wasm32'))
    joined = work/'joined.lsrk'
    joined.write_text(production + '\n' + join(['base/page/slab.lsrk', 'holds/stack.lsrk']))
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', joined.read_text(), re.M)
    assert len(names) == len(set(names)), 'duplicate K declaration'
    report['joined'] = dict(declarations=len(names), source_sha256=digest(joined.read_text()),
                            native64=verify(joined, 'native64'))
    build(src)
    print('Lean', report['rung1'], flush=True)
    phase = 'wasm32'
    wasm = work / 'replay.wasm'
    run(laser, 'build', suite, '--target=wasm32', '--release', '--lean', '-o', wasm)
    report['wasm_tests'] = int(run('node', 'oracle/wasm.js', wasm))
    assert report['wasm_tests'] == len(tests)
    for phase in ('page', 'holds'):
        report[phase] = check_owner(phase, work, run, verify, digest)
        print(phase, report[phase], flush=True)
    phase = 'rung3'
    report['rung3'] = integrated(lane, work, run)
    print(report['rung3'])
    groups = [report['page'], report['holds']]
    report['totals'] = dict(portable_rows=sum(counts.values()),
                            three_arm_tests=len(tests) + sum(g['tests'] for g in groups),
                            bounded_three_arm_tests=sum(g['bounded']['tests'] for g in groups),
                            wasm_tests=report['wasm_tests'] + sum(g['bounded']['wasm_tests'] for g in groups),
                            rejected=len(r2['rejected']) + sum(len(g['rejected']) for g in groups))
    print(report['totals'])


if __name__ == '__main__':
    assert sys.argv[1:] in ([], ['bench'])
    try:
        check(len(sys.argv) > 1)
    except Exception as err:
        report['failures'].append(str(err))
        raise
    finally:
        if len(sys.argv) == 1:
            report['commands'] = steps
            Path('evidence.json').write_text(json.dumps(report, indent=2)+'\n')
