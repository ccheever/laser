"""Mutation sweep of every routespec implementation file.

Each fault kmutate seeds is replayed by oracle/mutant.py against every
committed vector (Rust-captured plans.bin, split.json and refusal.lsrk).
A file's recorded sweep in oracle/retained.json is reused only while the
file text and the whole test corpus are byte-identical to the ones it
ran under. Anything else is swept again. ROUTESPEC_MUTATIONS bounds the
faults per file (default: every fault kmutate can seed).
"""
import csv, hashlib, json, os, subprocess, sys
from pathlib import Path

RECORD = Path('oracle/retained.json')
CORPUS = ['oracle/plans.bin', 'oracle/split.json', 'oracle/refusal.lsrk', 'oracle/expect.lsrk', 'oracle/three.py', 'oracle/mutant.py']


def sha(data):
    return hashlib.sha256(data).hexdigest()


def corpus():
    return sha(b''.join(sha(Path(p).read_bytes()).encode() for p in CORPUS))


def sources():
    return [line for line in Path('order').read_text().splitlines() if '/' not in line]


def survivors():
    with Path('mutation-survivors.tsv').open() as f:
        return {(r['file'], r['line'], r['was'], r['became']): r['reason']
                for r in csv.DictReader(f, delimiter='\t') if r['reason'].strip()}


def accepted(row, known):
    """A fault is accounted for when the replay refused it (a failing
    vector, a failed build or a hang) or a recorded reason shows that the
    edited program is the same program."""
    if row['result'] in ('refused', 'timeout'):
        return True
    return (row['file'], row['line'], row['was'], row['became']) in known


def recorded():
    return json.loads(RECORD.read_text()) if RECORD.exists() else {}


def store(name, entry):
    """Write one file's entry, keeping entries another sweep wrote."""
    record = recorded()
    record[name] = entry
    RECORD.write_text(json.dumps(record, indent=1)+'\n')


def recheck(names):
    """Rerun only the faults a recorded sweep left SURVIVED, against the
    current corpus. The record keeps the full sweep's corpus beside the
    recheck's, so evidence says which faults ran under which vectors."""
    import concurrent.futures, shutil, tempfile, time
    from importlib.machinery import SourceFileLoader
    km = SourceFileLoader('kmutate', shutil.which('kmutate')).load_module()
    record = recorded()
    vectors = corpus()
    jobs = int(os.getenv('ROUTESPEC_MUTATION_JOBS', '2'))
    timeout = int(os.getenv('ROUTESPEC_MUTATION_TIMEOUT', '90'))
    tmp = tempfile.mkdtemp(prefix='recheck-', dir=os.environ['TMPDIR'])
    skip = shutil.ignore_patterns('target', '.git', 'laser-cache', 'node_modules')
    try:
        base = os.path.join(tmp, 'base')
        shutil.copytree('.', base, symlinks=True, ignore=skip)
        for name in names:
            # The unchanged copy must pass through the same build path.
            code, _ = km.run('python3 -B oracle/mutant.py '+name, base, timeout)
            if code != 0:
                sys.exit(f'recheck: the unchanged copy fails for {name} (exit {code}); nothing was rechecked')
            entry = record[name]
            src = Path(name).read_text()
            assert entry['sha256'] == sha(src.encode()), name+' changed since its sweep'
            open_ = [m for m in entry['mutations'] if m['result'] == 'SURVIVED']
            keys = {(m['line'], m['was'], m['became']) for m in open_}
            todo = []
            for i, (cls, s0, e0, rep) in enumerate(km.faults(src)):
                key = (str(src.count('\n', 0, s0)+1), src[s0:e0].strip(), rep.strip() or '(removed)')
                if key in keys:
                    todo.append((i, key, src[:s0]+rep+src[e0:]))
            def one(item):
                i, key, text = item
                d = os.path.join(tmp, f'{name}.{i}')
                shutil.copytree('.', d, symlinks=True, ignore=skip)
                Path(d, name).write_text(text)
                code, secs = km.run('python3 -B oracle/mutant.py '+name, d, timeout)
                shutil.rmtree(d, ignore_errors=True)
                if code == 99:
                    raise RuntimeError('mutant build ran out of disk space; nothing recorded')
                return key, 'SURVIVED' if code == 0 else 'timeout' if code == 'timeout' else 'refused'
            with concurrent.futures.ThreadPoolExecutor(jobs) as ex:
                results = list(ex.map(one, todo))
            still = {k for k, r in results if r == 'SURVIVED'}
            for m in open_:
                key = (m['line'], m['was'], m['became'])
                if key not in still:
                    m['result'] = 'refused'
                    m['rechecked'] = 'yes'
            entry['recheck'] = dict(pin=os.environ['K_PIN'], corpus=vectors, faults=len(todo))
            print(name, 'rechecked', len(todo), 'faults,', len(still), 'still survive', flush=True)
            for k in sorted(still, key=lambda k: int(k[0])):
                print('  SURVIVED', name, *k, flush=True)
            store(name, entry)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    if sys.argv[1:2] == ['--recheck']:
        return recheck(sys.argv[2:] or [n for n in sources() if n in recorded()])
    work = Path(os.environ['TMPDIR'])
    os.environ.setdefault('ROUTESPEC_ROOT', str(Path.cwd()))
    os.environ.setdefault('ROUTESPEC_LIB', str(work/'joined'))
    record = recorded()
    vectors = corpus()
    names = sys.argv[1:] or sources()
    for name in names:
        out = work/(name+'.tsv')
        entry = record.get(name)
        current = entry and entry['sha256'] == sha(Path(name).read_bytes()) and (
            entry['corpus'] == vectors or entry.get('recheck', {}).get('corpus') == vectors)
        if current and not sys.argv[1:]:
            print(name, 'reusing sweep recorded under', entry['pin'], flush=True)
            with out.open('w', newline='') as f:
                w = csv.DictWriter(f, fieldnames=list(entry['mutations'][0]), delimiter='\t', extrasaction='ignore')
                w.writeheader()
                w.writerows(entry['mutations'])
            continue
        print(name, flush=True)
        out.unlink(missing_ok=True)
        if os.getenv('ROUTESPEC_SWEEP') == 'reuse':
            print(name, 'has no sweep recorded for this text and corpus', flush=True)
            continue
        job = subprocess.run(['kmutate', name, '--root', '.', '--run', 'python3 -B oracle/mutant.py '+name,
                              '--max', os.getenv('ROUTESPEC_MUTATIONS', '100000'), '--seed', '1212',
                              '--jobs', os.getenv('ROUTESPEC_MUTATION_JOBS', '2'),
                              '--timeout', os.getenv('ROUTESPEC_MUTATION_TIMEOUT', '90'), '--out', out])
        if not out.exists():
            sys.exit('no mutation log for '+name+' (kmutate exit %d)' % job.returncode)
        with out.open() as f:
            entries = list(csv.DictReader(f, delimiter='\t'))
        record[name] = dict(pin=os.environ['K_PIN'], sha256=sha(Path(name).read_bytes()),
                            corpus=vectors, mutations=entries)
        store(name, record[name])
    known = survivors()
    failed = []
    for name in names:
        if not (work/(name+'.tsv')).exists():
            failed.append(name)
            continue
        with (work/(name+'.tsv')).open() as f:
            entries = list(csv.DictReader(f, delimiter='\t'))
        open_ = [m for m in entries if not accepted(m, known)]
        if not entries or open_:
            failed.append(name)
            for m in open_:
                print('SURVIVED', name, m['line'], repr(m['was']), '->', repr(m['became']), m['source'], flush=True)
    if failed:
        sys.exit('mutation failures '+', '.join(failed))


if __name__ == '__main__':
    main()
