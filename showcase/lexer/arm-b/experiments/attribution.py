#!/usr/bin/env python3
"""[inferred] Reproduce conforming arm-b attribution variants, locally/offline.

Generated crates, binaries, equality/timing logs and hashes stay under raw/.
The ordinary arm-b sources and default feature set are never rewritten.
"""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import statistics
import subprocess

HERE = Path(__file__).resolve().parent
B = HERE.parent
ROOT = B.parents[2]
RAW = HERE / 'raw'
BENCH = B.parent / 'bench'
FLAGS = '-C target-cpu=native'
DEFAULT = 'prefix-1,paired-lines,fused'

# [inferred] Factorials expose order dependence, rather than assigning a
# scalar-vs-NEON delta to SIMD regardless of its fusion/state context.
VARIANTS = {
    'b': (DEFAULT, ''),
    'b-scalar': (DEFAULT + ',scalar', ''),
    'b-no-fused': ('prefix-1,paired-lines', ''),
    'b-no-prefix': ('short-scalar,paired-lines,fused', 'prefix0'),
    'b-no-paired': ('prefix-1,fused', ''),
    'b-no-shape': ('short-scalar', 'prefix0'),
    'b-no-shape-snapshot': ('short-scalar', 'snapshot-prefix0'),
    'b-scalar-no-fused': ('scalar', ''),
    'b-snapshot': (DEFAULT, 'snapshot'),
    'b-scalar-snapshot': (DEFAULT + ',scalar', 'snapshot'),
    'b-no-fused-snapshot': ('prefix-1,paired-lines', 'snapshot'),
    'b-scalar-no-fused-snapshot': ('scalar', 'snapshot'),
    'b-wide-store': (DEFAULT + ',wide-store', ''),
    'b-fields': (DEFAULT, 'fields'),
    'b-memory-last': (DEFAULT, 'memory-last'),
    'rust-frozen': ('scalar', 'port'),
    'rust-direct-scalar': ('scalar,port-vector', 'port'),
    'rust-direct-scalar-fused': ('scalar,port-vector,port-fused', 'port'),
    'rust-direct-scalar-state': ('scalar,port-vector,port-state', 'port-state'),
    'rust-direct-scalar-state-fused': ('scalar,port-vector,port-state,port-fused', 'port-state'),
    'rust-vector': ('port-vector,short-scalar', 'port-prefix0'),
    'rust-fused': ('scalar,port-fused', 'port'),
    'rust-vector-fused': ('port-vector,short-scalar,port-fused', 'port-prefix0'),
    'rust-state': ('scalar,port-state', 'port-state'),
    'rust-state-vector': ('port-vector,short-scalar,port-state', 'port-state-prefix0'),
    'rust-state-fused': ('scalar,port-fused,port-state', 'port-state'),
    'rust-state-vector-fused': ('port-vector,short-scalar,port-fused,port-state', 'port-state-prefix0'),
    'rust-all': ('port-vector,port-fused,port-state,prefix-1,paired-lines', 'port-state'),
}
C_VARIANTS = ['c-direct-scalar', 'c-vector', 'c-vector-ident', 'c-vector-line', 'c-vector-quote']

def replace(text, before, after, count=1):
    actual = text.count(before)
    if actual != count:
        raise RuntimeError(f'expected {count}, got {actual}: {before[:100]!r}')
    return text.replace(before, after)

def snapshot(source):
    source = replace(source, 'let mut out = Output {\n',
        'let mut saved_storage = [MaybeUninit::<Level>::uninit(); 5793];\n'
        '    let saved = saved_storage.as_mut_ptr().cast::<Level>();\n'
        '    let mut out = Output {\n')
    source = replace(source, 'let saved_depth = depth;\n',
        'let saved_depth = depth;\n'
        '        let saved_count = count;\n'
        '        for j in 0..count { saved.add(j).write(*levels.add(j)); }\n')
    source = replace(source, '        let mut p = pos;\n', '''
        // [inferred] Eager commits, snapshots and attribute clearing mirror
        // frozen Laser state, retaining b's scanner and 8-byte Level layout.
        count = new_count;
        if push {
            assert!(count < 5793);
            levels.add(count).write(Level { indent: indent as u32, epoch: 0 });
            count += 1;
        }
        if dirty { for j in 0..count { (*levels.add(j)).epoch = 1; } }
        let mut p = pos;
''')
    source = replace(source, '            out.enabled = false;\n',
        '            out.enabled = false;\n'
        '            count = saved_count;\n'
        '            for j in 0..count { levels.add(j).write(*saved.add(j)); }\n')
    begin = source.index('            // [inferred] Deferring this commit')
    end = source.index('            if depth == 0 {', begin)
    source = source[:begin] + '''
            if kinds != [1, 33] {
                for j in 0..count { (*levels.add(j)).epoch = 1; }
            }
''' + source[end:]
    source = replace(source, 'let mut epoch = 0;', 'let epoch = 0;')
    return source

def port_state(text):
    text = replace(text, '    attributes: bool,', '    epoch: u32,')
    text = replace(text, 'let mut count = 1;', 'let mut count = 1;\n    let mut epoch = 0;')
    text = text.replace('attributes: true', 'epoch')
    text = replace(text, '        for j in 0..count {\n            saved.add(j).write(*levels.add(j));\n        }',
        '        let mut new_count = count;\n        let mut push = false;\n        let mut dirty = false;')
    begin = text.index('            } else if indent >')
    end = text.index('        s.seen = 0;', begin)
    text = text[:begin] + '''
            } else if indent > (*levels.add(count - 1)).indent {
                push = true; emit(toks, 7, s.base, s.base, 1, &mut s);
            } else if indent < (*levels.add(count - 1)).indent {
                while indent < (*levels.add(new_count - 1)).indent { new_count -= 1; }
                let popped = count - new_count;
                let attrs = (*levels.add(new_count)).epoch == epoch;
                if popped == 1 && indent > (*levels.add(new_count - 1)).indent && attrs {
                    push = true;
                } else {
                    for _ in 0..popped { emit(toks, 8, s.base, s.base, 1, &mut s); }
                    dirty = true;
                    if indent != (*levels.add(new_count - 1)).indent { refusal = 2; }
                }
            }
        }
''' + text[end:]
    text = replace(text, '            count = saved_count;\n            for j in 0..count {\n                levels.add(j).write(*saved.add(j));\n            }', '')
    text = replace(text, '''            if s.first != 1 || s.second != 33 {
                for j in 0..count {
                    (*levels.add(j)).attributes = false;
                }
            }''', '''            count = new_count;
            if push { levels.add(count).write(Level { indent, epoch }); count += 1; }
            if dirty || s.first != 1 || s.second != 33 { epoch += 1; }''')
    text = replace(text, '    let mut backup = [MaybeUninit::<Level>::uninit(); 5794];\n', '')
    text = replace(text, '    let saved = backup.as_mut_ptr().cast::<Level>();\n', '')
    text = replace(text, '        let saved_count = count;\n', '')
    return text

def build(names):
    RAW.mkdir(exist_ok=True)
    bins = RAW / 'bin'
    bins.mkdir(exist_ok=True)
    env = dict(os.environ, RUSTFLAGS=FLAGS, CARGO_TARGET_DIR=str(RAW / 'target'), CARGO_NET_OFFLINE='true')
    receipts = {}
    for name in names:
        features, mode = VARIANTS[name]
        dest = RAW / 'crates' / name
        (dest / 'src').mkdir(parents=True, exist_ok=True)
        source = (B / 'src/lib.rs').read_text()
        scan_source = (B / 'src/scan.rs').read_text()
        if 'prefix0' in mode:
            # [inferred] Keep scalar spaces/digits while removing only the
            # identifier prefix. Removing prefix-1 alone would vectorize them.
            scan_source = replace(scan_source, '            4\n', '            0\n')
        if mode.startswith('snapshot'):
            source = snapshot(source)
        if mode == 'fields':
            source = replace(source, '                    self.toks.add(self.ntok).write(t);', '''
                    let dst = self.toks.add(self.ntok);
                    ptr_field_store(dst, t);
''')
            source += '''
#[inline(always)]
unsafe fn ptr_field_store(dst: *mut Token, t: Token) {
    // [inferred] Volatile fields force four physical stores; same ABI/output.
    std::ptr::addr_of_mut!((*dst).start).write_volatile(t.start);
    std::ptr::addr_of_mut!((*dst).end).write_volatile(t.end);
    std::ptr::addr_of_mut!((*dst).line).write_volatile(t.line);
    std::ptr::addr_of_mut!((*dst).col_kind).write_volatile(t.col_kind);
}
'''
        if mode == 'memory-last':
            source = replace(source, '                let t = out.last;',
                '                let t = if out.enabled && out.ntok > 0 { *toks.add(out.ntok - 1) } else { out.last };')
        port = mode.startswith('port')
        if port:
            frozen = (HERE / 'frozen.rs').read_text()
            if 'state' in mode:
                frozen = port_state(frozen)
            (dest / 'src/frozen.rs').write_text(frozen)
            source += '\npub mod frozen;\n'
        (dest / 'src/lib.rs').write_text(source)
        (dest / 'src/scan.rs').write_text(scan_source)
        tests = (B / 'src/tests.rs').read_text()
        tests = tests.replace('Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")',
                              f'PathBuf::from({json.dumps(str(ROOT))})')
        if port:
            tests = re.sub(r'(?<![A-Za-z_])lex\(', 'frozen::lex(', tests)
        (dest / 'src/tests.rs').write_text(tests)
        entry = 'lexer_arm_b::frozen::lex' if port else 'lexer_arm_b::lex'
        (dest / 'src/main.rs').write_text(f'fn main() {{ lexer_common::harness_main("{name}", {entry}) }}\n')
        manifest = (B / 'Cargo.toml').read_text()
        manifest = manifest.replace('path = "../common"', f'path = {json.dumps(str(B.parent / "common"))}')
        manifest = manifest.replace('path = "../../../ladder/02-lexer/rust"', f'path = {json.dumps(str(ROOT / "ladder/02-lexer/rust"))}')
        manifest = manifest.replace('[features]', '[features]\nport-vector = []\nport-fused = []\nport-state = []')
        (dest / 'Cargo.toml').write_text(manifest)
        cmd = ['cargo', 'build', '--offline', '--release', '--manifest-path', str(dest / 'Cargo.toml'), '--no-default-features', '--features', features]
        with (RAW / f'build-{name}.log').open('w') as log:
            subprocess.run(cmd, env=env, stdout=log, stderr=log, check=True)
        shutil.copy2(RAW / 'target/release/lexer_arm_b', bins / name)
        receipts[name] = dict(features=features, mode=mode, command=cmd,
            binary_sha256=sha(bins / name), source_sha256=sha(dest / 'src/lib.rs'), scan_sha256=sha(dest / 'src/scan.rs'))
        if port:
            receipts[name]['frozen_sha256'] = sha(dest / 'src/frozen.rs')
        print(f'built {name}', flush=True)
    prior = json.loads((RAW / 'builds.json').read_text()) if (RAW / 'builds.json').exists() else {}
    prior.update(receipts)
    (RAW / 'builds.json').write_text(json.dumps(prior, indent=2) + '\n')

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def equality(names, heldout=False):
    bins = [str(RAW / 'bin' / name) for name in names]
    commands = [['node', str(BENCH / 'same-spans.mjs'), str(RAW / 'bin/c'), *bins,
                 '--split', 'heldout' if heldout else 'dev'],
                ['node', str(BENCH / 'same-spans.mjs'), str(RAW / 'bin/c'), *bins,
                 '--input', str(BENCH / 'raw' / ('heldout-accepted.cat' if heldout else 'dev-accepted.cat'))]]
    if heldout:
        # [inferred] One final invocation covers files and concatenation;
        # no held-out path is read by building, tuning or timing.
        inputs = sorted(p for p in (BENCH / 'raw/heldout').iterdir() if p.is_file())
        inputs.append(BENCH / 'raw/heldout-accepted.cat')
        commands = [['node', str(BENCH / 'same-spans.mjs'), str(RAW / 'bin/c'), *bins,
                     *[arg for path in inputs for arg in ['--input', str(path)]]]]
    for i, cmd in enumerate(commands):
        result = subprocess.run(cmd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (RAW / f'equality-{"heldout" if heldout else "dev"}-{i}.log').write_text(result.stdout)
        print(result.stdout, end='', flush=True)
        if result.returncode:
            raise RuntimeError(f'span comparison failed: {cmd}')
    if not heldout:
        receipt = {name: sha(RAW / 'bin' / name) for name in ['c', *names]}
        (RAW / 'equality.json').write_text(json.dumps(receipt, indent=2) + '\n')

def timing(names, session):
    receipt = json.loads((RAW / 'equality.json').read_text())
    for name in ['c', *names]:
        if receipt[name] != sha(RAW / 'bin' / name):
            raise RuntimeError(f'{name}: equality receipt does not bind current binary')
    names = ['b', 'c'] + [n for n in names if n != 'b']
    if session % 2 == 0:
        names.reverse()
    cmd = ['node', str(BENCH / 'run.mjs'), *[str(RAW / 'bin' / n) for n in names],
           '--input', str(BENCH / 'raw/dev-accepted.cat'), '--rounds', '11', '--iters', '101',
           '--warmup', '15', '--unofficial', '--out', str(RAW / f'session-{session}.jsonl')]
    with (RAW / f'session-{session}.log').open('w') as log:
        subprocess.run(cmd, stdout=log, stderr=log, check=True)
    print(f'session {session} complete', flush=True)

def test_variants():
    # [inferred] Reuse the existing differential, canary, allocation and guard
    # tests, routing their entry to the port for port builds.
    env = dict(os.environ, RUSTFLAGS=FLAGS, CARGO_TARGET_DIR=str(RAW / 'test-target'), CARGO_NET_OFFLINE='true')
    results = []
    for name in ['rust-frozen', 'rust-all', 'rust-direct-scalar-state-fused', 'b-snapshot', 'b-scalar-snapshot']:
        cmd = ['cargo', 'test', '--offline', '--release', '--manifest-path',
               str(RAW / 'crates' / name / 'Cargo.toml'), '--no-default-features',
               '--features', VARIANTS[name][0], '--lib', '--', '--nocapture']
        with (RAW / f'test-{name}.log').open('w') as log:
            result = subprocess.run(cmd, env=env, stdout=log, stderr=log)
        results.append(dict(name=name, command=cmd, exit_code=result.returncode))
        print(f'{name}: exit {result.returncode}', flush=True)
    (RAW / 'variant-tests.json').write_text(json.dumps(results, indent=2) + '\n')
    if any(r['exit_code'] for r in results):
        raise RuntimeError('variant tests failed; see individual logs')

def summarize():
    rows = []
    for file in sorted(RAW.glob('session-*.jsonl')):
        session = int(file.stem.split('-')[1])
        data = [json.loads(line) for line in file.read_text().splitlines()]
        for name in ['c', *VARIANTS, *C_VARIANTS]:
            times = [r['ns_median'] / 1e6 for r in data if Path(r['binary']).name == name]
            if not times: continue
            b = statistics.median([r['ns_median'] / 1e6 for r in data if Path(r['binary']).name == 'b'])
            c = statistics.median([r['ns_median'] / 1e6 for r in data if Path(r['binary']).name == 'c'])
            med = statistics.median(times)
            rows.append(dict(session=session, variant=name, median_ms=med, min_ms=min(times), max_ms=max(times), ratio_b=med/b, ratio_c=med/c))
        print(f'{file.name}: {len(data)} rows, load {min(r["load_avg"][0] for r in data):.2f}–{max(r["load_avg"][0] for r in data):.2f}')
    (RAW / 'summary.json').write_text(json.dumps(rows, indent=2) + '\n')
    for r in rows:
        print(f'{r["session"]} {r["variant"]:32s} {r["median_ms"]:.4f} [{r["min_ms"]:.4f}, {r["max_ms"]:.4f}] /b {r["ratio_b"]:.3f} /c {r["ratio_c"]:.3f}')

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['build', 'check', 'time', 'heldout', 'summary', 'test'])
    parser.add_argument('--names', help='comma-separated subset; default all variants')
    parser.add_argument('--session', type=int, default=1)
    args = parser.parse_args()
    selected = args.names.split(',') if args.names else list(VARIANTS) + ([] if args.action == 'build' else C_VARIANTS)
    if args.action == 'build': build(selected)
    elif args.action == 'check': equality(selected)
    elif args.action == 'heldout': equality(selected, heldout=True)
    elif args.action == 'time': timing(selected, args.session)
    elif args.action == 'summary': summarize()
    elif args.action == 'test': test_variants()
