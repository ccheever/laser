"""Use the group check entry points without scheduling unchanged sweeps."""
from pathlib import Path
import csv
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def windows_inputs(base):
    paths = [base / 'types.lsrk'] + [
        p for p in (base / 'windows').rglob('*')
        if p.is_file() and p.name != 'evidence.json' and '__pycache__' not in p.parts
    ]
    return {str(p.relative_to(base)): sha(p) for p in paths}


def windows_sample(tmp, sampling, app, cases, laser):
    # Recheck the *new* assembly and stock vectors before replaying the
    # original module reports. The scratch check already verified its inputs.
    prior = json.loads(Path('../oracle/windows-sweep.json').read_text())
    assert prior['compiler'] == os.environ.get('K_PIN', os.environ.get('LASER_PIN'))
    assert prior['exact3'] == os.environ['EXACT3_PIN']
    table = Path('oracle/mutations.tsv')
    paths = [app, cases, Path(laser), table] + [
        tmp / f for f in ('windows.lsrk', 'replay.lsrk', 'route.lsrk', 'vectors.tsv')
    ]
    assert {p.name: sha(p) for p in paths} == prior['sha256'], 'Windows replay inputs changed'
    with tempfile.TemporaryDirectory(dir=tmp) as directory:
        root = Path(directory)
        with table.open() as stream:
            reader = csv.DictReader(stream, delimiter='\t')
            rows = list(reader)
        for module in sampling.modules:
            with (root / (module + '.tsv')).open('w', newline='') as stream:
                writer = csv.DictWriter(stream, fieldnames=reader.fieldnames,
                                        delimiter='\t', lineterminator='\n')
                writer.writeheader()
                writer.writerows(r for r in rows if r['file'] == module + '.lsrk')
        result = sampling.sample(root, rerun=False)
        assert result == prior['sweep']
        assert (root / 'mutations.tsv').read_bytes() == table.read_bytes()
        (tmp / 'mutations.tsv').write_bytes(table.read_bytes())
    result['original_command'] = result.pop('command')
    result['command'] = 'sampling.sample(rerun=False)'
    print('Windows verified prior sweep', result, flush=True)
    return result


def verify_windows_report(report):
    """Only credit a replay when the group actually reached the verifier."""
    prior = json.loads(Path('oracle/windows-sweep.json').read_text())
    for key in ('compiler', 'exact3', 'sha256'):
        if report.get(key) != prior[key]:
            raise ValueError(f'Windows {key} differs from the verified sweep')
    expected = prior['sweep']
    expected['original_command'] = expected['command']
    expected['command'] = 'sampling.sample(rerun=False)'
    two = report['rungs'].get('2')
    if not isinstance(two, dict) or two.get('kmutate') != expected:
        raise ValueError('Windows sweep replay missing or inconsistent')


def stage_windows(base):
    # Only an isolated group-check tree may select the replay argument.
    assert base.resolve() != Path.cwd().resolve()
    prior = json.loads(Path('oracle/windows-sweep.json').read_text())
    assert windows_inputs(base) == prior['sources'], 'Windows check or dependency changed'
    path = base / 'windows/oracle/check.py'
    source = path.read_text()
    default = '    two["kmutate"]=sampling.sample(tmp)'
    assert source.count(default) == 1
    selected = '''    import runpy
    replay_sample = runpy.run_path('../oracle/group_sweeps.py')['windows_sample']
    two["kmutate"] = replay_sample(tmp, sampling, app, cases, laser)'''
    path.write_text(source.replace(default, selected))


def input_sources(base):
    # The group hashes the assembled K and replay. Also bind the scripts,
    # source vectors, original evidence and sampler identities we consumed.
    paths = [base / 'input' / 'check.sh', base / 'input' / 'join.list',
             base / 'input' / 'evidence.json']
    paths.extend((base / 'input').rglob('*.lsrk'))
    paths.extend(p for p in (base / 'input/oracle').rglob('*') if p.is_file()
                 and p.suffix in ('.py', '.tsv', '.pin'))
    return {str(p.relative_to(base)): sha(p) for p in sorted(paths)}


def input_sweeps(report, replay, sweep):
    """Authenticate the recorded campaign after rebuilding the actual inputs."""
    prior = json.loads(Path('evidence.json').read_text())
    for key in ('compiler', 'exact3', 'source_sha256'):
        assert prior[key] == report[key], key
    two = prior['rungs']['2']
    assert hashlib.sha256(replay.encode()).hexdigest() == two['replay_sha256']
    results = two['sweeps']
    files = list(sweep.implementations())
    assert sorted(results) == sorted(p.name for p in files)
    for path in files:
        manifest = Path('oracle/sweeps', path.stem + '.tsv')
        data = results[path.name]
        assert data['manifest_sha256'] == sha(manifest), path
        assert data['manifest_pin'] == re.search(r'git=([0-9a-f]{40})', manifest.with_suffix('.pin').read_text())[1]
        assert data['compiler'] == report['compiler'], path
        rows = sweep.rows(manifest)
        assert len(rows) == data['seeded'] == data['refused'] == 40 and data['survived'] == 0
        assert data['test_failures'] + data['compile_rejected'] == len(rows)
        lines = path.read_text().splitlines()
        for row in rows:
            assert row['file'] == path.name and row['result'] == 'refused', row
            assert 0 < int(row['line']) <= len(lines)
            assert lines[int(row['line']) - 1].strip() == row['source'], row
        data['original_command'] = data.pop('command')
        data['command'] = 'verify saved manifest and replay hashes'
    print('Input verified', len(files), 'recorded sweeps', flush=True)
    return results


def stage_input(base):
    assert base.resolve() != Path.cwd().resolve()
    hashes = json.loads(Path('oracle/input-sweep.json').read_text())
    assert input_sources(base) == hashes, 'Input check or dependency changed'
    # Keep every standalone test and both generated-source comparisons.
    # Substitute only the unconditional queue of fresh random campaigns.
    path = base / 'input/oracle/check.py'
    source = path.read_text()
    default = '        sweeps={p.name:pool.submit(sweep.replay,p,p.name in refresh) for p in files}'
    collect = "    report['rungs'][2]['sweeps']={p:f.result() for p,f in sweeps.items()}"
    assert source.count(default) == source.count(collect) == 1
    selected = '''        import runpy
        assert not refresh
        verify = runpy.run_path('../oracle/group_sweeps.py')['input_sweeps']
        sweeps = verify(report, replay_source(), sweep)'''
    path.write_text(source.replace(default, selected).replace(
        collect, "    report['rungs'][2]['sweeps']=sweeps"))


def native_failures(results):
    # The diagnostic runs all integration targets with a regenerated
    # fixture. It must not add failures to the stock mirror's roster.
    names = {}
    complete = True
    for label in ('reference_oracle', 'diagnostic'):
        row = results[label]
        failed = sorted(re.findall(r'^---- (.+) stdout ----$', row.get('output', ''), re.M))
        names[label] = failed
        complete &= row['passed'] + row['failed'] > 0
        complete &= len(failed) == row['failed'] and bool(row['exit']) == bool(failed)
    return dict(names, complete=complete,
                matched=complete and names['reference_oracle'] == names['diagnostic'])


def native():
    # The group's "all" command includes an unconditionally fresh kmutate
    # campaign. Use the same non-sweep stages, including the fixed fault tests.
    root = Path(os.environ['CARGO_TARGET_DIR']) / 'native'
    result = dict(stages={}, rungs={}, sweep='unchanged files, no new sweep')
    for stage in ['oracle', 'k', 'join', 'generated', 'integrated']:
        output = root / (stage + '.json')
        output.unlink(missing_ok=True)
        args = ['bash', 'check.sh', stage]
        code = subprocess.run(args).returncode
        status = result['stages'][stage] = dict(command=' '.join(args), exit=code)
        try:
            data = json.loads(output.read_text())
        except (OSError, ValueError):
            # Leave the original compiler or inventory error at the end
            # of the group log. A missing stage file is secondary.
            status['error'] = f'native {stage} exited {code} without a valid report'
            print(status['error'], flush=True)
        else:
            status['evidence'] = data
        if 'error' in status or (code and stage != 'integrated'):
            result['passed'] = False
            Path('evidence.json').write_text(json.dumps(result, indent=2) + '\n')
            return code or 1
        for key in ('compiler', 'compiler_sha256', 'exact3', 'rustc', 'host'):
            assert result.setdefault(key, data[key]) == data[key]
        for rung, tests in data['rungs'].items():
            out = result['rungs'].setdefault(rung, {})
            for key, value in tests.items():
                if key != 'commands':
                    assert out.setdefault(key, value) == value, key
        if stage == 'join':
            env = dict(os.environ, TMPDIR=str(root))
            call = ('import sys,json;sys.path.insert(0,"oracle");import check,audit;'
                    'print(json.dumps(audit.semantic(check.run)))')
            tests = subprocess.check_output([sys.executable, '-B', '-c', call], text=True, env=env)
            result['rungs']['2']['audit_mutations'] = json.loads(tests)
    result['passed'] = not any(item['exit'] for item in result['stages'].values())
    three = result['rungs']['3']
    if 'diagnostic' in three['results']:
        comparison = native_failures(three['results'])
        three['failure_comparison'] = comparison
        result['passed'] &= comparison['matched']
        print('Native stock and diagnostic failures', comparison, flush=True)
    Path('evidence.json').write_text(json.dumps(result, indent=2) + '\n')
    return int(not result['passed'])


if __name__ == '__main__':
    assert sys.argv[1:] == ['native']
    sys.exit(native())
