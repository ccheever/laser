"""Check the published split and build all production transitions in group order."""
import csv
from collections import Counter
from pathlib import Path
import re
import os
import json
from records import joined_fragment, stage, with_operations
from dependencies import VENDOR

SCHEMA = ['group', 'paths', 'needs', 'ready', 'state']
# These remain independent native owner builds with the portable entry points
# from their respective groups in the full transition join.
NATIVE = {'base/page/directory.lsrk', 'base/counters.lsrk', 'base/ties.lsrk', 'base/page/slab.lsrk', 'holds/stack.lsrk'}
SPECIAL = {'base/page/directory_bounded.lsrk', 'base/bounded.lsrk', 'base/page/bounded.lsrk','holds/bounded.lsrk'}


def joined_report(group):
    # The lead keeps combined results separate from group-owned evidence.
    return Path('oracle/joined')/(group+'.json')


def coverage(rows):
    # Count the Rust input lines separately. A partial file contributes
    # its full input size here, never a count of lines translated.
    totals = [dict(files=0, rust_lines=0) for _ in range(5)]
    for row in rows:
        rung = int(row['rung'])
        assert 0 <= rung <= 4, row
        totals[rung]['files'] += 1
        totals[rung]['rust_lines'] += int(row['rust_lines'])
    return dict(by_rung={str(i): total for i, total in enumerate(totals)},
                statuses=dict(Counter(row['status'] for row in rows)),
                ledgers=dict(Counter(row['ledger'] for row in rows)))


def manifest(report=None):
    lines = Path('GROUPS.tsv').read_text().splitlines()
    # Keep one audited row per file. A lead row is retired on the merge
    # that brings in the owning group's row.
    owners = {}
    for line in lines[1:]:
        group, paths, *_ = line.split('\t')
        owners.update(dict.fromkeys(paths.split(','), group))
    expected, claims = {}, {}
    for path in [Path('coverage.csv'), *sorted(Path('.').glob('*/coverage.csv'))]:
        with path.open() as ledger:
            reader = csv.DictReader(ledger)
            assert reader.fieldnames == 'rust_path rust_lines kind status rung k_paths notes'.split(), path
            for row in reader:
                name = row['rust_path']
                assert name not in expected, ('duplicate coverage', name, path)
                if path.parent != Path('.'):
                    assert path.parent.name == owners[name], ('wrong group', name, path)
                assert row['status'] in ('complete','partial','adapter','untouched','replayed'), row
                assert row['status'] != 'replayed' or row['kind'] == 'test', row
                expected[name] = int(row['rust_lines'])
                claims[name] = dict(row, ledger=str(path))
    # Count the trailing empty physical line, as in the pinned inventory.
    rust = Path(os.environ['LANE_ROOT'])/'rust'
    actual = {p.relative_to(rust).as_posix(): len(p.read_bytes().split(b'\n'))
              for p in (rust/'game/store').rglob('*.rs')}
    assert actual == expected, ('Rust inventory differs', actual.items() ^ expected.items())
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
        writers[group]['coverage'] = coverage([claims[p] for p in paths])
        assigned.update(paths)
    assert assigned == set(expected) == set(actual)
    if report is not None:
        report['coverage'] = coverage(claims.values())
    return writers


def sources(writers):
    files = [*VENDOR, Path('types.lsrk'), *sorted(p for p in Path('shared').glob('*.lsrk') if not p.name.endswith('_test.lsrk'))]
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
    return with_operations(files)


def group_checks(writers, work, run):
    errors = []
    for group, info in writers.items():
        folder = Path(group)
        check = folder/'check.sh'
        if not check.is_file():
            info['check'] = 'root suite' if info['sources'] else 'awaiting sources'
            continue
        if (folder/'checks.json').is_file():
            info['check'] = 'pending joined results'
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
        part = joined_fragment(path)
        for name in re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', part, re.M):
            if name in symbols:
                raise RuntimeError(f'{name} declared in {symbols[name]} and {path}')
            symbols[name] = str(path)
        text += part+'\n'
    joined.write_text(text)
    native = work/'native'
    imports = stage(native, joined)
    result = dict(declarations=len(symbols), source_sha256=digest(text),
                  native64=verify(native/joined.name, 'native64'), imports=imports)
    run_laser = os.environ['LASER']
    output = run(run_laser, 'build', native/joined.name, '--release', '--lean', '--emit-abi',
                 work/'joined_abi', '--static-lib', work/'libjoined.a', '--json')
    assert json.loads(output)['ok']
    result['built'] = True
    return result
