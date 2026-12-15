"""Seed kmutate faults into every implementation file.

Stage 1 (kmutate's command) builds the mutated copy for wasm32, replays
plans.gz, generated.gz and limits.txt (Rust's committed answers) and runs
private.lsrk. Stage 2 takes each survivor, builds it natively and runs the
unchanged Rust tests of contract-lower through the adapter. A fault that
both stages accept must be listed in mutation-survivors.tsv as the same
program."""
from pathlib import Path
from join import src, library, parts
import csv, hashlib, os, shutil, sys, subprocess

MAX = 40
JOBS = 3

def variants(file, line, was, became):
    lines = (src/file).read_text().expandtabs(2).split('\n')
    text = lines[line-1]
    at = -1
    while True:
        at = text.find(was, at+1)
        if at < 0:
            return
        changed = lines[:]
        changed[line-1] = text[:at]+became+text[at+len(was):]
        yield '\n'.join(changed)

def stage2(repo, work, prefix, row):
    """Return True when every placement of the fault fails a Rust test."""
    abi = repo/'contract/lower/term_abi/libterm.a'
    original = abi.read_bytes()
    body = library(True)
    own = (src/row['file']).read_text().expandtabs(2)
    assert body.count(own) == 1
    refused = []
    try:
        for k, text in enumerate(variants(row['file'], int(row['line']), row['was'], row['became'])):
            code = prefix+body.replace(own, text)
            folder = work/'stage2'/hashlib.sha256(code.encode()).hexdigest()[:20]
            folder.mkdir(parents=True, exist_ok=True)
            (folder/'term.lsrk').write_text(code)
            build = subprocess.run([os.environ['LASER'], 'build', 'term.lsrk', '--release', '--static-lib', 'libterm.a'],
                                   cwd=folder, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            (folder/'build.log').write_text(build.stdout)
            if build.returncode:
                refused.append(True)
                continue
            shutil.copyfile(folder/'libterm.a', abi)
            test = subprocess.run(['cargo', 'test', '--offline', '--locked', '-p', 'contract-lower', '--no-fail-fast', '--', '--test-threads=2'],
                                  cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            (folder/'cargo.log').write_text(test.stdout)
            assert 'error[' not in test.stdout, test.stdout[-2000:]
            refused.append(test.returncode != 0)
    finally:
        abi.write_bytes(original)
    return bool(refused) and all(refused)

def mutations(work, repo=None, selected=(), seed=1254):
    digest = hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest()
    work = work/str(seed)/digest
    work.mkdir(exist_ok=True, parents=True)
    os.environ.update(TERM_MUTATION_WORK=str(work), TMPDIR=str(work))
    prefix = library()[:-len(library(True))]
    (work/'prefix').write_text(prefix)
    cmd = 'python3 -B oracle/fault.py'
    allowed = [line.split('\t')[:4] for line in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]]
    summary = {}
    unexplained = []
    for file in selected or parts:
        path = work/(file+'.tsv')
        path.unlink(missing_ok=True)
        result = subprocess.run(['kmutate', file, '--root', '.', '--run', cmd, '--max', str(MAX), '--jobs', str(JOBS),
                                 '--seed', str(seed), '--timeout', '900', '--out', path],
                                cwd=src, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (work/(file+'.log')).write_text(result.stdout)
        print(result.stdout.strip().splitlines()[-1] if result.stdout.strip() else file, flush=True)
        with path.open() as f:
            rows = list(csv.DictReader(f, delimiter='\t'))
        assert rows, f'kmutate seeded nothing in {file}'
        counts = {}
        for row in rows:
            result = row['result']
            fault = [row[key] for key in ('file', 'line', 'was', 'became')]
            if result == 'SURVIVED':
                if fault in allowed:
                    result = 'equivalent'
                elif repo is not None and stage2(repo, work, prefix, row):
                    result = 'refused by Rust tests'
                else:
                    unexplained.append(fault)
            counts[result] = counts.get(result, 0)+1
        summary[file] = counts
        print(file, counts, flush=True)
    if unexplained:
        for fault in unexplained:
            print('SURVIVED', *fault, sep='\t')
        raise RuntimeError(f'{len(unexplained)} unexplained survivors')
    return summary

if __name__ == '__main__':
    print(mutations(Path(sys.argv[1]).resolve(), None, sys.argv[2:]))
