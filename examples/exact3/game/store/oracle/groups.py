"""Check the published split and build all production transitions in group order."""
import csv
from pathlib import Path
import re
import os
import json
from records import stage

SCHEMA = ['group', 'paths', 'needs', 'ready', 'state']
VENDOR = [Path('vendor/data')/(x+'.lsrk') for x in ('text','digest','codec','refusal')]
# These remain independent native owner builds with the portable entry points
# from their respective groups in the full transition join.
NATIVE = {'base/counters.lsrk', 'base/ties.lsrk', 'base/page/slab.lsrk', 'holds/stack.lsrk'}
SPECIAL = {'base/bounded.lsrk', 'base/page/bounded.lsrk','holds/bounded.lsrk'}


def manifest():
    with Path('coverage.csv').open() as ledger:
        expected = {r['rust_path']: int(r['rust_lines']) for r in csv.DictReader(ledger)}
    lines = Path('GROUPS.tsv').read_text().splitlines()
    assert lines[0] == '\t'.join(SCHEMA)
    writers, assigned = {}, set()
    for line in lines[1:]:
        group, paths, needs, ready, state = line.split('\t')
        assert re.fullmatch('[a-z0-9_]+', group) and group not in writers
        paths = paths.split(',')
        assert not assigned.intersection(paths) and len(set(paths)) == len(paths)
        assert needs == '-' or set(needs.split(',')) <= writers.keys(), (group, needs)
        assert ready in ('yes', 'no') and state in ('open', 'lead', 'done')
        total = sum(expected[p] for p in paths)
        assert 800 <= total <= 6000, (group, total)
        writers[group] = dict(files=len(paths), rust_lines=total, state=state, ready=ready)
        assigned.update(paths)
    assert assigned == set(expected) and len(assigned) == 61
    return writers


def sources(writers):
    files = [*VENDOR, Path('types.lsrk')]
    for group, info in writers.items():
        root = Path(group)
        join_list = root/'JOIN.txt'
        if join_list.exists():
            names = [s.strip() for s in join_list.read_text().splitlines()
                     if s.strip() and not s.strip().startswith('#')]
            paths = [root/name for name in names]
        else:
            paths = sorted(root.glob('*.lsrk'))
        if group == 'base':
            paths.extend(sorted((root/'page').glob('*.lsrk')))
        info['sources'] = []
        for path in paths:
            assert path.resolve().is_relative_to(root.resolve()) and path.suffix == '.lsrk', path
            if path.as_posix() in SPECIAL or re.search(r'^owner ', path.read_text(), re.M):
                continue
            assert path not in files, path
            files.append(path)
            info['sources'].append(str(path))
    return files


def group_checks(writers, work, run):
    errors = []
    for group, info in writers.items():
        folder = Path(group)
        check = folder/'check.sh'
        if not check.is_file():
            info['check'] = 'root suite' if info['sources'] else 'awaiting sources'
            continue
        print('Group', group, flush=True)
        try:
            result = run('./check.sh', cwd=folder.resolve())
            info['check'] = 'passed'
        except (OSError, RuntimeError) as error:
            result = str(error)
            info['check'] = 'failed'
            errors.append(group + '\n' + result)
        (work/(group+'-check.log')).write_text(result)
    return errors


def combined(writers, work, run, verify, digest):
    paths = sources(writers)
    joined = work/'joined.lsrk'
    text = ''
    symbols = {}
    for path in paths:
        part = path.read_text()
        for name in re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', part, re.M):
            if name in symbols:
                raise RuntimeError(f'{name} declared in {symbols[name]} and {path}')
            symbols[name] = str(path)
        text += part+'\n'
    joined.write_text(text)
    result = dict(declarations=len(symbols), source_sha256=digest(text),
                  native64=verify(joined, 'native64'))
    run_laser = os.environ['LASER']
    native = work/'native'
    result['imports'] = stage(native, joined)
    output = run(run_laser, 'build', native/joined.name, '--release', '--lean', '--emit-abi',
                 work/'joined_abi', '--static-lib', work/'libjoined.a', '--json')
    assert json.loads(output)['ok']
    result['built'] = True
    return result
