#!/usr/bin/env python3
"""Bounded ranking/join experiment; only Python stdlib and existing Node/rustc."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parent
ARMS = ('direct-ts', 'indexed-ts', 'indexed-rust')


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fixture(name):
    # All IDs are unique per entity table; relation rows may be repeated/orphaned.
    if name == 'empty':
        return {key: [] for key in ('answers', 'comments', 'votes', 'upvotes', 'people', 'scores')}
    if name == 'adversarial':
        return dict(
            answers=[[900000000007, 1, 1, 0], [91, 1, 0, 8], [7, 0, 1, 5],
                     [800000000003, 2, 1, 5], [3, 0, 0, 5], [19, 3, 1, 1]],
            comments=[[40, 7, 2, 400], [2, 7, 1, 20], [33, 7, 1, 330],
                      [5, 999, 0, 50], [9, 900000000007, 0, 90]],
            votes=[[7, -1], [7, 1], [999, 1]],
            upvotes=[[7, 2], [7, 999], [7, 1], [7, 2], [91, 3], [999, 2]],
            people=[[1, 0], [2, 25], [3, 30], [2, 26]],
            scores=[[91, 4], [7, 4], [800000000003, 4], [3, 4], [19, -5], [7, 4]])
    n, m = (100, 500) if name == 'ordinary' else (10000, 50000)
    ids = [100000000003 + i * 104729 for i in range(n)]
    answers = [[aid, i % 13, int(i % 5 == 0), (i * 37) % 101] for i, aid in enumerate(ids)]
    comments = [[700000000009 + i * 97, ids[(i * 31) % n] if i % 11 else 999999999991,
                 (i * 17) % 47, i % 1009 - 500] for i in range(m)]
    votes = [[aid, i % 3 - 1] for i, aid in enumerate(ids) if i % 7]
    votes += [[ids[1], -1], [999999999991, 1]]
    upvotes = [[ids[(i * 19) % n], i % 211] for i in range(n * 2)]
    people = [[i, i + 1000 if i % 17 else 0] for i in range(200)]
    scores = [[aid, i % 23 - 11] for i, aid in enumerate(ids) if i % 9]
    return dict(answers=answers, comments=comments, votes=votes, upvotes=upvotes, people=people, scores=scores)


def encode_input(g):
    keys = ('answers', 'comments', 'votes', 'upvotes', 'people', 'scores')
    lines = [' '.join(str(len(g[key])) for key in keys)]
    lines.extend(' '.join(map(str, row)) for key in keys for row in g[key])
    return ('\n'.join(lines) + '\n').encode()


def reference(g):
    """Intentionally simple scanning oracle, not a port of the indexed algorithm."""
    def last_value(rows, aid, fallback=0):
        found = fallback
        for key, value in rows:
            if key == aid:
                found = value
        return found

    result = []
    for ordinal, (aid, provider, sample, created) in enumerate(g['answers']):
        if sample and provider:
            suppressed = False
            for other in g['answers']:
                if other[1] == provider and other[2] == 0:
                    suppressed = True
                    break
            if suppressed:
                continue
        score = last_value(g['scores'], aid)
        vote = 0
        for key, direction in g['votes']:
            if key == aid:
                vote = direction
                break
        # Decorated ordinals make the stable ordering contract explicit.
        comments = [(c[2], i, c[0], c[3]) for i, c in enumerate(g['comments']) if c[1] == aid]
        comments.sort()
        voters = []
        for key, person in g['upvotes']:
            if key == aid:
                value = last_value(g['people'], person)
                if value:
                    voters.append(value)
        row = [aid, score, vote, len(comments)]
        for _, _, cid, payload in comments:
            row.extend((cid, payload))
        row.extend([len(voters)] + voters)
        result.append((-score, created, ordinal, row))
    result.sort()
    return (str(len(result)) + '\n' + ''.join(' '.join(map(str, item[3])) + '\n' for item in result)).encode()


def percentile(values, fraction):
    return sorted(values)[max(0, math.ceil(len(values) * fraction) - 1)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--rustc', default=shutil.which('rustc') or str(Path.home() / '.cargo/bin/rustc'))
    parser.add_argument('--node', default=shutil.which('node') or 'node')
    parser.add_argument('--fixtures', default='empty,adversarial,ordinary,stress')
    parser.add_argument('--samples', type=int, default=30)
    args = parser.parse_args()
    if args.samples < 30 or args.samples % 3:
        parser.error('--samples must be at least 30 and divisible by 3')
    names = args.fixtures.split(',')
    if any(name not in ('empty', 'adversarial', 'ordinary', 'stress') for name in names):
        parser.error('unknown fixture')
    args.out.mkdir(parents=True, exist_ok=False)
    events = args.out / 'processes.jsonl'
    failures = []

    def fail(stage, error, actual=None, expected=None):
        number = len(failures) + 1
        record = dict(number=number, stage=stage, error=str(error))
        # Distinct witnesses survive multiple independent failures.
        for label, value in (('actual', actual), ('expected', expected)):
            if value is not None:
                path = args.out / ('failure-%04d.%s.txt' % (number, label))
                path.write_bytes(value)
                record[label + '_file'] = path.name
        failures.append(record)
        with (args.out / 'failures.jsonl').open('a') as log:
            log.write(json.dumps(record) + '\n')
        print('FAIL', stage, str(error), flush=True)
        return dict(failed=True, error=str(error), failure_number=number)

    def launch(command, data=b''):
        start = time.perf_counter_ns()
        child = subprocess.Popen(list(map(str, command)), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        # Launch record survives a later failed or interrupted child.
        with events.open('a') as log:
            log.write(json.dumps(dict(event='launch', pid=child.pid, command=list(map(str, command)), utc=time.time())) + '\n')
        stdout, stderr = child.communicate(data)
        elapsed = time.perf_counter_ns() - start
        with events.open('a') as log:
            log.write(json.dumps(dict(event='exit', pid=child.pid, returncode=child.returncode, elapsed_ns=elapsed, stderr=stderr.decode(errors='replace'))) + '\n')
        if child.returncode:
            raise RuntimeError('child failed: ' + stderr.decode(errors='replace'))
        return stdout, elapsed, child.pid

    versions = {}
    for key, command in [('node', [args.node, '--version']), ('rustc', [args.rustc, '--version', '--verbose'])]:
        try:
            versions[key] = launch(command)[0].decode().strip()
        except Exception as error:
            versions[key] = fail('version:' + key, error)
    rust_binary = args.out.resolve() / 'indexed-rust'
    flags = ['--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=generic', '-C', 'debuginfo=0']
    rust_available = False
    try:
        launch([args.rustc, ROOT / 'kernel.rs', *flags, '-o', rust_binary])
        rust_available = True
    except Exception as error:
        fail('rust-compile', error)
    metadata = dict(utc=time.time(), runner_pid=os.getpid(), python=platform.python_version(), platform=platform.platform(),
                    machine=platform.machine(), logical_cpus=os.cpu_count(), load=os.getloadavg(), versions=versions,
                    rust_flags=flags, node_flags=['--disable-warning=ExperimentalWarning'], warmup_per_batch=3,
                    samples_per_arm_fixture=args.samples, batches=3, fixtures=names,
                    source_hashes={p.name: digest(p.read_bytes()) for p in sorted(ROOT.iterdir()) if p.is_file()},
                    binary_sha256=digest(rust_binary.read_bytes()) if rust_available else None,
                    timing='samples_ns are kernel-only including per-call indexes and nested outputs; cycle_ns includes the complete measured loop with replacement/reclamation that occurs inside it; decoding/serialization separate; subprocess is not FFI',
                    warmup_characterization='three-iteration short-warmup exploratory; not steady-state')
    (args.out / 'metadata.json').write_text(json.dumps(metadata, indent=2) + '\n')

    def command(arm, samples, warmup, broken=''):
        if arm == 'indexed-rust':
            if not rust_available:
                raise RuntimeError('Rust arm unavailable after recorded compile failure')
            return [rust_binary, samples, warmup]
        return [args.node, '--disable-warning=ExperimentalWarning', ROOT / 'kernel.ts', arm.split('-')[0], samples, warmup, broken]

    def invoke(arm, data, expected, samples, warmup, broken=''):
        actual = None
        try:
            raw, elapsed, pid = launch(command(arm, samples, warmup, broken), data)
            actual = raw
            header, actual = raw.split(b'\n', 1)
            stats = json.loads(header)
            if len(stats['samples_ns']) != samples or stats['cycle_ns'] < 0:
                raise AssertionError('invalid sample metadata')
            equal = actual == expected  # Complete byte comparison, never a checksum-only check.
            if equal == bool(broken):
                raise AssertionError('broken control escaped' if broken else 'full output differs')
            return dict(arm=arm, failed=False, launch_pid=pid, subprocess_ns=elapsed, output_bytes=len(actual),
                        output_sha256=digest(actual), full_output_equal=equal,
                        cycle_ns_per_sample=stats['cycle_ns'] / samples, **stats)
        except Exception as error:
            return dict(arm=arm, **fail('invocation:' + arm + (':' + broken if broken else ''), error, actual, expected))

    adversarial = fixture('adversarial')
    # Hand-authored expectation checks the oracle's semantic assumptions independently.
    known = (b'5\n7 4 -1 3 2 20 33 330 40 400 2 26 26\n800000000003 4 0 0 0\n'
             b'3 4 0 0 0\n91 4 0 0 1 30\n19 -5 0 0 0\n')
    try:
        sentinel = reference(adversarial)
        if sentinel != known:
            fail('oracle-semantic-sentinel', 'oracle differs from hand-authored expectation', sentinel, known)
    except Exception as error:
        fail('oracle-semantic-sentinel', error)
    controls = [dict(control=broken, **invoke('direct-ts', encode_input(adversarial), known, 1, 0, broken)) for broken in ('order', 'visibility')]
    (args.out / 'controls.json').write_text(json.dumps(controls, indent=2) + '\n')

    manifests, records, summary = {}, [], {}
    for name in names:
        try:
            g = fixture(name)
            start = time.perf_counter_ns()
            data = encode_input(g)
            serialize_input_ns = time.perf_counter_ns() - start
            start = time.perf_counter_ns()
            expected = reference(g)
            reference_ns = time.perf_counter_ns() - start
        except Exception as error:
            fail('fixture:' + name, error)
            continue
        manifests[name] = dict(counts={key: len(value) for key, value in g.items()}, input_bytes=len(data),
                               input_sha256=digest(data), expected_bytes=len(expected), expected_sha256=digest(expected),
                               serialize_input_ns=serialize_input_ns, reference_ns=reference_ns)
        if name in ('empty', 'adversarial'):
            (args.out / (name + '.input.txt')).write_bytes(data)
            (args.out / (name + '.expected.txt')).write_bytes(expected)
        print('fixture', name, 'oracle complete; starting arms', flush=True)
        cold_order = ARMS if names.index(name) % 2 == 0 else ARMS[::-1]
        for arm in cold_order:
            record = dict(fixture=name, phase='cold-subprocess', batch=None, **invoke(arm, data, expected, 1, 0))
            records.append(record)
            with (args.out / 'samples.jsonl').open('a') as log:
                log.write(json.dumps(record) + '\n')
        for batch in range(3):
            # Three rotations give every arm each position once per fixture.
            offset = (batch + names.index(name)) % len(ARMS)
            order = ARMS[offset:] + ARMS[:offset]
            for position, arm in enumerate(order):
                record = dict(fixture=name, phase='warm-kernel', batch=batch, position=position,
                              **invoke(arm, data, expected, args.samples // 3, 3))
                records.append(record)
                with (args.out / 'samples.jsonl').open('a') as log:
                    log.write(json.dumps(record) + '\n')
        summary[name] = {}
        for arm in ARMS:
            batches = [r for r in records if r['fixture'] == name and r['arm'] == arm and r['phase'] == 'warm-kernel' and not r['failed']]
            samples = [n for r in batches for n in r['samples_ns']]
            if not samples:
                summary[name][arm] = dict(n=0, failed=True)
                continue
            summary[name][arm] = dict(n=len(samples), median_ns=statistics.median(samples), p95_ns=percentile(samples, .95),
                                      p99_ns=percentile(samples, .99), min_ns=min(samples), max_ns=max(samples),
                                      cycle_ns_per_sample=[r['cycle_ns_per_sample'] for r in batches],
                                      cycle_median_ns_per_sample=statistics.median(r['cycle_ns_per_sample'] for r in batches))
        (args.out / 'fixtures.json').write_text(json.dumps(manifests, indent=2) + '\n')
        (args.out / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
        print(name, json.dumps(summary[name]), flush=True)
    (args.out / 'failures.json').write_text(json.dumps(failures, indent=2) + '\n')
    if failures:
        print('FAIL: %d failures collected; see failures.json and distinct witnesses' % len(failures), flush=True)
        sys.exit(1)
    print('PASS: full independent outputs match; both broken controls rejected', flush=True)


if __name__ == '__main__':
    main()
