#!/usr/bin/env python3
"""[inferred] Dev-only tuning/ablation runner; no heldout path is accepted."""
# @ref LLP 0002.003#36-benchmark-discipline — dev-only, native CPU, identical harness
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
DEV = HERE.parent / 'bench/raw/dev-accepted.cat'
LADDER = HERE.parents[2] / 'ladder/02-lexer/bench/input.exact'
RUSTFLAGS = '-C target-cpu=native'
ABLATIONS = ('no-output', 'no-state', 'classify-only', 'no-ident-output', 'ablate-')

def stamp():
    return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')

def bench(binary, variant, iters, log, file=DEV, warmup=30):
    result = json.loads(subprocess.check_output([str(binary), '--bench', str(file), '--iters', str(iters), '--warmup', str(warmup)]))
    if file == DEV and (result['refusals'] or result['bytes_consumed'] != result['bytes']):
        raise RuntimeError(f'accepted corpus must finish without refusal: {result}')
    row = dict(utc=stamp(), load=list(os.getloadavg()), variant=variant, input=str(file),
               rustflags=RUSTFLAGS, input_sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
               binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), **result)
    with log.open('a') as out:
        out.write(json.dumps(row) + '\n')
    if file == DEV:
        print(json.dumps(row), flush=True)
    return row

def build_b(features, output, defaults=True):
    env = dict(os.environ, RUSTFLAGS=RUSTFLAGS)
    cmd = ['cargo', 'build', '--release', '--manifest-path', str(HERE / 'Cargo.toml')]
    if not defaults:
        cmd += ['--no-default-features']
    if features:
        cmd += ['--features', features]
    subprocess.run(cmd, env=env, check=True)
    shutil.copy2(HERE / 'target/release/lexer_arm_b', output)

def build_a(source, dest, features):
    # [inferred] Instrument a TEMPORARY copy; never edit the other lane's source.
    # Scratch template stores remain present when observable output is removed.
    dest.mkdir()
    (dest / 'src').mkdir()
    text = (source / 'src/lib.rs').read_text()
    digest = hashlib.sha256(text.encode()).hexdigest()
    # [inferred] Fail visibly if arm (a) changes, rather than silently measuring
    # a partial ablation. Only the first depth==0 is indentation handling;
    # the second still emits newlines on the cheap depth-zero path.
    replacements = [
        ('self.ptr.add(self.len).write(t);', 'if !cfg!(feature = "no-output") { self.ptr.add(self.len).write(t); }', 1),
        ('if depth > 0 && indent == 0 {', 'if !cfg!(feature = "no-state") && depth > 0 && indent == 0 {', 1),
        ('saved_levels.clone_from(&levels);', 'if !cfg!(feature = "no-state") { saved_levels.clone_from(&levels); }', 1),
        ('if depth == 0 {', 'if !cfg!(feature = "no-state") && depth == 0 {', 2),
        ('23 | 25 | 27 => depth += 1,', '23 | 25 | 27 if !cfg!(feature = "no-state") => depth += 1,', 1),
        ('24 | 26 | 28 => depth = depth.saturating_sub(1),', '24 | 26 | 28 if !cfg!(feature = "no-state") => depth = depth.saturating_sub(1),', 1),
        ('levels.clone_from(&saved_levels);', 'if !cfg!(feature = "no-state") { levels.clone_from(&saved_levels); }', 1),
        ('if !attribute {', 'if !cfg!(feature = "no-state") && !attribute {', 1),
    ]
    for before, after, count in replacements:
        if text.count(before) != count:
            raise RuntimeError(f'arm (a) instrumentation expected {count} copies of {before!r}')
        text = text.replace(before, after, 1)
    text += """
// [inferred] Independent classifier-only ablation, outside ordinary lex.
pub unsafe fn classify_lex(src: *const u8, n: usize, _: *mut Token, _: usize, _: *mut Refusal) -> LexOut {
    let mut sum = 0u64;
    for &b in std::slice::from_raw_parts(src, n) {
        let flags = u64::from(b.is_ascii_alphanumeric() || b == b'_')
            | (u64::from(b.is_ascii_digit()) << 1)
            | (u64::from(matches!(b, b' ' | b'\\t')) << 2)
            | (u64::from(matches!(b, b'"' | b'`')) << 3)
            | (u64::from(b == b'\\n') << 4)
            | (u64::from(b"(){}[],:?.=+-*/%<>!&|".contains(&b)) << 5);
        sum = sum.wrapping_add(flags);
    }
    std::hint::black_box(sum);
    LexOut { ntok: 0, nref: 0, consumed: n }
}
"""
    (dest / 'src/lib.rs').write_text(text)
    (dest / 'src/main.rs').write_text('fn main() { lexer_common::harness_main("a", if cfg!(feature = "classify-only") { lexer_arm_a_profile::classify_lex } else { lexer_arm_a_profile::lex }) }\n')
    common = source.parent / 'common'
    (dest / 'Cargo.toml').write_text(f'''[package]
name = "lexer_arm_a_profile"
version = "0.1.0"
edition = "2021"
[dependencies]
lexer_common = {{ path = {json.dumps(str(common))} }}
[features]
no-output = []
no-state = []
classify-only = []
[workspace]
''')
    env = dict(os.environ, RUSTFLAGS=RUSTFLAGS)
    cmd = ['cargo', 'build', '--release', '--manifest-path', str(dest / 'Cargo.toml')]
    if features:
        cmd += ['--features', features]
    subprocess.run(cmd, check=True, env=env)
    return dest / 'target/release/lexer_arm_a_profile', digest

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('mode', choices=['tune', 'profile', 'compare', 'per-file', 'matrix'])
    p.add_argument('--arm-a', type=Path, default=HERE.parent / 'arm-a')
    p.add_argument('--iters', type=int, default=301)
    p.add_argument('--rounds', type=int, default=3)
    p.add_argument('--file-iters', type=int, default=51)
    p.add_argument('--binaries', help='use preserved name=path binaries instead of building')
    p.add_argument('--variants', default='base=,scalar=scalar,wide=wide-lines,short=short-scalar')
    p.add_argument('--log', type=Path, default=HERE / 'raw/measurements.jsonl')
    args = p.parse_args()
    raw = (HERE / 'raw').resolve()
    args.log = args.log.resolve()
    if raw not in args.log.parents:
        p.error('--log must be inside arm-b/raw/')
    args.log.parent.mkdir(parents=True, exist_ok=True)
    print(json.dumps(dict(utc=stamp(), rustflags=RUSTFLAGS,
                          rustc=subprocess.check_output(['rustc', '--version'], text=True).strip(),
                          input=str(DEV), input_sha256=hashlib.sha256(DEV.read_bytes()).hexdigest())), flush=True)
    with tempfile.TemporaryDirectory(prefix='sc-armb-') as tmp:
        tmp = Path(tmp)
        bins = []
        if args.mode in ('tune', 'per-file', 'matrix'):
            expected = None
            for spec in (args.binaries or args.variants).split(','):
                name, features = spec.split('=', 1)
                preserved = args.binaries or features.startswith('@')
                binary = Path(features.lstrip('@')).resolve() if preserved else tmp / name
                if not preserved:
                    build_b(features.replace('+', ','), binary, defaults=False)
                bins.append((name, binary))
                if not any(a in features for a in ABLATIONS):
                    spans = subprocess.check_output([str(binary), '--spans', str(DEV)])
                    if expected is None:
                        expected = spans
                    elif spans != expected:
                        raise RuntimeError(f'{name}: accepted-corpus span mismatch')
        elif args.mode == 'profile':
            for name, features in [('b-full', ''), ('b-no-output', 'no-output'), ('b-no-state', 'no-state'), ('b-neither', 'no-state,no-output'), ('b-classify', 'classify-only')]:
                binary = tmp / name
                build_b(features, binary)
                bins.append((name, binary))
            for name, features in [('a-full', ''), ('a-no-output', 'no-output'), ('a-no-state', 'no-state'), ('a-neither', 'no-state,no-output'), ('a-classify', 'classify-only')]:
                binary, digest = build_a(args.arm_a.resolve(), tmp / name, features)
                print(json.dumps(dict(utc=stamp(), source=str(args.arm_a), sha256=digest, variant=name)), flush=True)
                bins.append((name, binary))
        else:
            b = tmp / 'b'
            build_b('', b)
            a, digest = build_a(args.arm_a.resolve(), tmp / 'a', '')
            failures = []
            files = sorted((HERE.parent / 'bench/raw/dev').iterdir())
            for file in files:
                ra = subprocess.check_output([str(a), '--spans', str(file)])
                rb = subprocess.check_output([str(b), '--spans', str(file)])
                if ra != rb:
                    failures.append(str(file))
            print(json.dumps(dict(utc=stamp(), arm_a_sha256=digest, files=len(files), mismatches=failures)), flush=True)
            if failures:
                raise SystemExit(1)
        for r in range(args.rounds):
            for name, binary in bins if r % 2 == 0 else reversed(bins):
                if args.mode in ('per-file', 'matrix'):
                    if args.mode == 'matrix':
                        bench(binary, name, args.iters, args.log)
                        row = bench(binary, name, args.iters, args.log, LADDER)
                        print(json.dumps(dict(shape='ladder', **row)), flush=True)
                    rows = [bench(binary, name, args.file_iters if args.mode == "matrix" else args.iters, args.log, file, 5)
                            for file in sorted((HERE.parent / 'bench/raw/dev').iterdir()) if file.is_file()]
                    print(json.dumps(dict(utc=stamp(), variant=name, round=r, files=len(rows),
                                          refused_files=sum(x['refusals'] > 0 for x in rows),
                                          ns_sum=sum(x['ns_median'] for x in rows))), flush=True)
                else:
                    bench(binary, name, args.iters, args.log)
        for name, binary in bins:
            dest = args.log.parent / (args.log.stem + '-bins')
            dest.mkdir(exist_ok=True)
            shutil.copy2(binary, dest / name)

if __name__ == '__main__':
    main()
