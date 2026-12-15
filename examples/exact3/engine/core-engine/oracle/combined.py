"""Build the merged production graph, and run landed checks on private copies."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import traceback
import records


def manifest():
    with open('GROUPS.tsv') as stream:
        groups = list(csv.DictReader(stream, delimiter='\t'))
    seen = set()
    for row in groups:
        name = row['group']
        assert re.fullmatch('[a-z0-9_]+', name) and name not in seen, name
        assert row['needs'] == '-' or set(row['needs'].split(',')) <= seen, name
        assert row['ready'] in ('yes', 'no') and row['state'] in ('open', 'lead', 'done'), name
        seen.add(name)
    return groups


def inputs(root):
    listing = root / 'join.list'
    if listing.exists():
        return [root / line.strip() for line in listing.read_text().splitlines()
                if line.strip() and not line.startswith('#')]
    return sorted((p for p in root.glob('*.lsrk')
                   if not p.stem.endswith(('_test', '_tests')) and not p.stem.startswith('test_')),
                  key=lambda p: (p.name != 'types.lsrk', p.name))


def assemble(groups, order):
    seen = set()
    symbols = {}
    chunks = []
    imports = []
    working = set()
    base = Path.cwd()

    def add(path):
        path = path.resolve()
        assert path.is_relative_to(base) and path.suffix == '.lsrk', path
        relative = str(path.relative_to(base))
        data = path.read_bytes()
        key = hashlib.sha256(data).hexdigest()
        if key in seen:
            return
        if key in working:
            raise ValueError(f'import cycle through {relative}')
        working.add(key)
        body = []
        for line in data.decode().splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if match:
                file, names = match.groups()
                dependency = path.parent / file
                if not dependency.exists() and file == 'types.lsrk':
                    dependency = base / file
                add(dependency)
                imports.extend((relative, x.strip()) for x in names.split(','))
            else:
                body.append(line)
        for line in body:
            match = re.match(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_]\w*)', line)
            if match:
                name = match[1]
                if name in symbols:
                    raise ValueError(f'{name} declared in {symbols[name]} and {relative}')
                symbols[name] = relative
        order.append(relative)
        chunks.append('\n'.join(body) + '\n')
        working.remove(key)
        seen.add(key)

    for path in ('vendor/kernel/schema/types', 'vendor/base/002/text', 'vendor/kernel/schema/common',
                 'vendor/base/002/number', 'vendor/kernel/schema/numbers', 'vendor/kernel/schema/build/json',
                 'vendor/kernel/schema/node', 'vendor/kernel/schema/paint_order', 'types'):
        add(Path(path + '.lsrk'))
    for group in groups:
        root = Path(group['group'])
        if root.is_dir():
            for path in inputs(root):
                add(path)
    for path, name in imports:
        if name not in symbols:
            raise ValueError(f'{path} imports missing {name}')
    return '\n'.join(chunks)


def group_checks(c, groups, result):
    for group in groups:
        name = group['group']
        if name == 'paint' or not Path(name).is_dir():
            continue
        tests = Path(name) / 'check.sh'
        if not tests.is_file():
            result[name] = dict(passed=False, error='check.sh absent')
            continue
        path = c.scratch / 'checks' / name
        if path.exists():
            shutil.rmtree(path)
        # Preserve relative includes of frozen declarations and lead helpers.
        shutil.copytree(Path.cwd(), path, ignore=shutil.ignore_patterns('.git', '__pycache__'))
        evidence = path / name / 'evidence.json'
        evidence.unlink(missing_ok=True)
        log = c.scratch / (name + '-check.log')
        cmd = ['bash', 'check.sh']
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1')
        if os.getenv('LANE_ROOT'):
            env['BASH_ENV'] = str(Path(os.environ['LANE_ROOT']) / 'lane-env.sh')
        print('Checking', name, flush=True)
        with log.open('w') as stream:
            run = subprocess.run(cmd, cwd=path / name, stdout=stream, stderr=subprocess.STDOUT,
                                 env=env)
        info = dict(command=f'cd {name} && bash check.sh', exit=run.returncode, passed=run.returncode == 0)
        if evidence.is_file():
            try:
                info['evidence'] = json.loads(evidence.read_text())
            except (ValueError, OSError) as e:
                info.update(passed=False, error=str(e))
        if run.returncode:
            info['error'] = log.read_text()[-2500:]
            print(info['error'], flush=True)
        result[name] = info


def check(c, full):
    groups = manifest()
    result = c.report['combined'] = dict(order=[], groups={}, passed=False)
    if full:
        group_checks(c, groups, result['groups'])
    try:
        result['imports'] = records.probe(c.scratch / 'records')
        source = assemble(groups, result['order'])
        result['sha256'] = hashlib.sha256(source.encode()).hexdigest()
        c.build('combined', source)
        c.run('rustc', '--edition=2021', '-O', 'oracle/threshold.rs', '-o', c.scratch / 'threshold')
        c.run(c.scratch / 'threshold')
        result['threshold'] = dict(command='rustc -O oracle/threshold.rs && ./threshold',
                                   colours=16777216, equal=0)
        result['passed'] = all(g['passed'] for g in result['groups'].values())
    except Exception:
        result['error'] = traceback.format_exc()[-2000:]
        print(result['error'], flush=True)
    return result['passed']
