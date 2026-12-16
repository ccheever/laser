"""Check the exact inputs and outcomes of each independent vector replay."""
import csv
import hashlib
import os
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
oracle = root / 'oracle'
ledger = oracle / 'kmutate-pins.tsv'
results = oracle / 'kmutate-8.tsv'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def group(paths):
    # sha256sum format, relative POSIX paths, bytewise name order.
    return digest(''.join(f'{digest(p.read_bytes())}  {p.relative_to(root).as_posix()}\n'
                          for p in sorted(paths)).encode())


def read(path):
    with path.open(newline='') as source:
        return list(csv.DictReader(source, delimiter='\t'))


def pins():
    scripts = [root / 'check.sh', *oracle.rglob('*.py'), *oracle.rglob('*.js')]
    tests = [*oracle.rglob('*.lsrk'), *oracle.rglob('*.rs'), oracle / 'mutations.tsv']
    if (oracle / 'audit.tsv').exists():
        tests.append(oracle / 'audit.tsv')
    impl = sorted(root.glob('*.lsrk'))
    source = group(impl + list((root / 'shared').rglob('*.lsrk')))
    vendor = group((root / 'vendor').rglob('*.lsrk'))
    vectors = digest((oracle / 'vectors.txt').read_bytes())
    rows = read(results)
    assert {r['file'] for r in rows} == {p.name for p in impl}
    reasons = read(root / 'mutation-survivors.tsv')
    for p in impl:
        sample = [r for r in rows if r['file'] == p.name]
        assert len(sample) == 40
        for row in sample:
            assert row['result'] in ('refused', 'SURVIVED')
            if row['result'] == 'SURVIVED':
                assert any(all(row[k] == r[k] for k in ('file', 'line', 'was', 'became'))
                           and r['reason'].strip() for r in reasons), row
        yield dict(file=p.name, compiler=os.environ['K_PIN'], seed=sample[0]['seed'],
                   trials=str(len(sample)), refused=str(sum(r['result']=='refused' for r in sample)),
                   file_sha256=digest(p.read_bytes()), vectors_sha256=vectors,
                   scripts_sha256=group(scripts), tests_sha256=group(tests),
                   shared_sha256=source, vendor_sha256=vendor,
                   results_sha256=digest(results.read_bytes()))


def record(directory):
    # Read the raw kmutate output only after all fast and full baselines pass.
    with results.open('w', newline='') as out:
        writer = csv.writer(out, delimiter='\t', lineterminator='\n')
        writer.writerow(['file', 'line', 'class', 'was', 'became', 'result', 'seed'])
        for p in sorted(root.glob('*.lsrk')):
            raw = (directory / (p.stem + '.tsv')).read_text().splitlines()
            assert raw[0].split('\t') == 'file line class was became result seconds source'.split()
            seed = (directory / (p.stem + '.seed')).read_text().strip()
            for line in raw[1:]:
                row = line.split('\t', 7)
                assert row[0] == p.name and len(row) == 8
                writer.writerow(row[:6] + [seed])
    rows = list(pins())
    with ledger.open('w', newline='') as out:
        writer = csv.DictWriter(out, list(rows[0]), delimiter='\t', lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)


def verify():
    version = subprocess.check_output([os.environ["LASER"], "--version"], text=True)
    if "git=" + os.environ["K_PIN"] not in version.split():
        raise SystemExit("compiler differs from K_PIN")
    expected = read(ledger)
    actual = list(pins())
    if actual != expected:
        raise SystemExit('stale mutation results: check compiler, sources, tests, scripts and vectors')
    return {r['file']: int(r['refused']) for r in actual}


if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == 'record':
        record(Path(sys.argv[2]))
    print(verify())
