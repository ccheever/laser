"""Reproduce TC4 schedule searches offline; the CLI owns the lock per epoch."""
import argparse
import json
import hashlib
import statistics
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, default=ROOT / 'target/tile-tune-shapes')
    parser.add_argument('--family', choices=('all', 'gemm', 'gemv', 'attention'), default='all')
    parser.add_argument('--audit', action='store_true', help='Audit retained journals and write summary.json; no GPU access')
    parser.add_argument('--epochs', type=int, default=3)
    parser.add_argument('--runs', type=int, default=25)
    args = parser.parse_args()
    os.chdir(ROOT)
    args.output.mkdir(parents=True, exist_ok=True)
    if args.audit:
        audit(args.output)
        return
    env = dict(os.environ, CARGO_NET_OFFLINE='true')
    binary = ROOT / 'target/release/laser'
    cases = []
    if args.family in ('all', 'gemm'):
        for name, n, k in [('q-o', 2048, 2048), ('k-v', 512, 2048), ('gate-up', 8192, 2048), ('down', 2048, 8192)]:
            cases.append(('gemm-' + name, 'gemm.tile',
                          ['M=512', f'N={n}', f'K={k}', 'BK=32', 'THREADS=128'],
                          ['MATMUL=mpp,simdgroup,scalar', 'BM=16,32,64', 'BN=16,32,64']))
    if args.family in ('all', 'gemv'):
        for name, m, k in [('q-o', 2048, 2048), ('k-v', 512, 2048), ('gate-up', 8192, 2048), ('down', 2048, 8192)]:
            cases.append(('gemv-' + name, 'q4_matvec_search.tile',
                          [f'M={m}', f'Q={k//32}', 'BB=8', 'MATMUL=simdgroup'],
                          ['THREADS=64,128,256', 'GEMV_ROWS=1,2,4', 'GEMV_UNROLL=1,2,4']))
    if args.family == 'attention':
        cases.append(('attention-1024', 'attend_decode.tile', ['L=1024', 'D=64'],
                      ['SPLITS=1,4,8,16,32,64', 'THREADS=32,64,128,256']))
    failures = []
    for name, source, fixed, axes in cases:
        output = args.output / (name + '.json')
        if any((args.output / (name + ext)).exists() for ext in ('.json', '.jsonl', '.log')):
            raise SystemExit('Use a fresh output path; evidence already exists for ' + name)
        argv = [str(binary), 'tile', 'tune', 'crates/laser-tile/examples/' + source]
        for value in fixed:
            argv += ['--param', value]
        for value in axes:
            argv += ['--search', value]
        argv += ['--epochs', str(args.epochs), '--runs', str(args.runs), '--instability', '0.15', '--out', str(output)]
        start = time.time()
        print(name, 'start', flush=True)
        with (args.output / (name + '.log')).open('x') as log:
            result = subprocess.run(argv, env=env, stdout=log, stderr=subprocess.STDOUT)
        record = dict(argv=argv, cwd=str(ROOT), unix_start=start, unix_end=time.time(),
                      exit_code=result.returncode, unofficial=True, machine='Studio B, shared',
                      locking='CLI holds shared GPU lock separately per epoch')
        with (args.output / 'commands.jsonl').open('a') as journal:
            journal.write(json.dumps(record) + '\n')
        print(name, 'exit', result.returncode, 'elapsed', round(time.time() - start, 2), flush=True)
        if result.returncode:
            failures.append(name)
            continue
        with (args.output / (name + '-replay.log')).open('x') as log:
            replay = subprocess.run([str(binary), 'tile', 'run', '--schedule', str(output)], env=env,
                                    stdout=log, stderr=subprocess.STDOUT)
        if replay.returncode:
            failures.append(name + '-replay')
    if failures:
        raise SystemExit('Failed/no eligible winner: ' + ', '.join(failures))



def audit(root):
    """Independent arithmetic/check-order audit of the retained CLI evidence."""
    prior = {'gemm-q-o': (64, 32), 'gemm-k-v': (16, 64),
             'gemm-gate-up': (64, 64), 'gemm-down': (64, 64),
             'gemv-q-o': (128, 1, 2), 'gemv-k-v': (64, 1, 2),
             'gemv-gate-up': (64, 2, 2), 'gemv-down': (64, 1, 2),
             'attention-1024': (8, 256)}
    summary = {}
    for path in sorted(root.glob('*.jsonl')):
        if path.name == 'commands.jsonl':
            continue
        rows = [json.loads(line) for line in path.read_text().splitlines()]
        header = rows[0]
        candidates = [r for r in rows if r['event'] == 'candidate']
        ranks = [r for r in rows if r['event'] == 'rank']
        samples = [r for r in rows if r['event'] == 'samples']
        rejections = [r for r in rows if r['event'] == 'rejected']
        assert len(candidates) == header['candidates'] == len(ranks)
        rejected_before_timing = {r['id'] for r in rejections if r['phase'] == 'admission'}
        assert all(r['id'] not in rejected_before_timing for r in samples)
        assert hashlib.sha256(header['provenance']['source'].encode()).hexdigest() == header['provenance']['source_sha256']
        pools = {}
        for rank in ranks:
            data = [r for r in samples if r['id'] == rank['id']]
            if rank['rejection']:
                continue
            assert len(data) == header['epochs'] >= 3
            medians = [statistics.median(r['samples_seconds']) for r in data]
            pool = [s for r in data for s in r['samples_seconds']]
            assert all(len(r['samples_seconds']) == header['runs_per_epoch'] for r in data)
            assert abs(statistics.median(pool) - rank['median_seconds']) < 1e-14
            assert (max(medians) / min(medians) - 1 > header['instability']) == rank['unstable']
            pools[rank['id']] = pool
        eligible = [r for r in ranks if not r['rejection'] and not r['unstable']]
        expected = min(eligible, key=lambda r: (r['median_seconds'], r['id'])) if eligible else None
        selected = rows[-1]['winner']
        assert selected == (expected['id'] if expected else None)
        if selected is not None:
            schedule = json.loads(path.with_suffix('.json').read_text())
            assert hashlib.sha256(path.read_bytes()).hexdigest() == schedule['journal_sha256']
        starts = [r for r in rows if r['event'] == 'epoch_start']
        ends = [r for r in rows if r['event'] == 'epoch_end']
        if pools:
            assert len(ends) == header['epochs']
            assert all(r['lock_seconds'] < 600 for r in ends)
            assert all(r['lock'] for r in starts)
            assert all(a['order'] != b['order'] for a, b in zip(starts, starts[1:]) if len(a['order']) > 1)
        loads = [load for r in samples for load in (r['load_before'][0], r['load_after'][0])]
        pool = sorted(pools[selected]) if selected is not None else []
        previous = None
        if path.stem in prior:
            fields = ('BM', 'BN') if path.stem.startswith('gemm-') else ('THREADS', 'GEMV_ROWS', 'GEMV_UNROLL') if path.stem.startswith('gemv-') else ('SPLITS', 'THREADS')
            previous = next(r for r in ranks if tuple(int(r['values'][n]) for n in fields) == prior[path.stem]
                            and (not path.stem.startswith('gemm-') or r['values']['MATMUL'] == 'mpp'))
        summary[path.stem] = dict(candidates=len(candidates), admitted=len({r['id'] for r in samples}),
            rejections={c: sum(r['code'] == c for r in rejections) for c in sorted({r['code'] for r in rejections})},
            unstable=sum(r['unstable'] for r in ranks), samples=sum(len(r['samples_seconds']) for r in samples),
            winner=expected, previous_choice=previous,
            p10_us=pool[int(.1*(len(pool)-1))]*1e6 if pool else None,
            p90_us=pool[int(.9*(len(pool)-1))]*1e6 if pool else None,
            max_lock_seconds=max((r['lock_seconds'] for r in ends), default=0),
            load_1m_range=[min(loads), max(loads)] if loads else None,
            validated_elements=sum(r['comparison']['elements'] for r in rows if r['event'] == 'validated'),
            source_sha256=header['provenance']['source_sha256'])
    (root / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print('AUDIT PASS:', sum(r['candidates'] for r in summary.values()), 'candidates;',
          sum(r['samples'] for r in summary.values()), 'samples')


if __name__ == '__main__':
    main()
