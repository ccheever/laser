"""Validate the actual sample before accepting any kmutate exit status."""
import csv
from pathlib import Path
import sys, os, json, hashlib, shutil
from replay import recorded, assemble


def audit(directory, files):
    with open('mutation-survivors.tsv') as source:
        allowed = {(row['file'], int(row['line']), row['change'])
                   for row in csv.DictReader(source, delimiter='\t') if row['reason'].strip() and row['seed']=='1'}
    totals = {}
    for name in files:
        lines = Path(name).read_text().splitlines()
        remaining = {item for item in allowed if item[0] == name}
        with (Path(directory) / (name + '.tsv')).open() as source:
            rows = list(csv.DictReader(source, delimiter='\t'))
        if len(rows) != 40:
            raise SystemExit(f'{name}: expected 40 mutations')
        refused = 0
        for row in rows:
            num = int(row['line'])
            if row['file'] != name or not 1 <= num <= len(lines) or row['source'] != lines[num-1].strip():
                raise SystemExit(f'{name}:{num}: stale mutation sample')
            if row['result'] == 'refused':
                refused += 1
                continue
            key = (name, num, row['was'] + ' to ' + row['became'])
            if row['result'] != 'SURVIVED' or key not in remaining:
                raise SystemExit(f"unexplained {row['result']}: {key}")
            remaining.remove(key)
        if remaining:
            raise SystemExit(f'unmatched survivor explanations: {sorted(remaining)}')
        totals[name] = dict(seeded=len(rows), refused=refused)
    return totals


archive = Path('oracle/mutations')
manifest = Path('oracle/mutation-pins.json')
files = sorted(p for p in Path('order').read_text().split() if '/' not in p and p!='escape_data.lsrk')


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def hashes(paths):
    return {str(p):digest(p.read_bytes()) for p in sorted(paths)}


def inputs():
    paths = {Path('order'), Path('check.sh'), Path('mutation-survivors.tsv')}
    paths.update(Path('.').rglob('*.lsrk'))
    paths.update(p for p in Path('oracle').rglob('*') if p.suffix in {'.py','.rs','.sh','.txt','.js'})
    paths.update(p for p in Path('vendor').rglob('*') if p.is_file() and '__pycache__' not in p.parts)
    return dict(laser=os.environ['K_PIN'], sha256=hashes(paths),
                joined_sha256=digest(assemble().encode()), full_sha256=digest(recorded().encode()))


def fingerprint(name, directory):
    # Hash the exact generated fast input, including its selected private cases
    # and Rust answers. Also pin modules copied next to it and the runner.
    paths = {Path(p) for p in ['check.sh','oracle/check.py','oracle/replay.py','oracle/link.py',
                               'oracle/test_report.py','oracle/mutate.sh','oracle/mutations.py',name]}
    paths.update(Path('.').glob('*types.lsrk'))
    paths.update(Path('vendor').rglob('*.lsrk'))
    return dict(laser=os.environ['K_PIN'], focused_sha256=digest(recorded(name).encode()),
                dependencies_sha256=digest(json.dumps(hashes(paths),sort_keys=True).encode()),
                report_sha256=digest((directory/(name+'.tsv')).read_bytes()))


def current(name, data):
    entry = data.get('files',{}).get(name,{})
    if not entry or not (archive/(name+'.tsv')).exists():
        return False
    return entry.get('fingerprint') == fingerprint(name,archive) and (
        'fallback_sha256' not in entry or entry['fallback_sha256']==digest(recorded().encode()))


def verify_archive(names):
    data = json.loads(manifest.read_text())
    if sorted(names)!=files or sorted(data['files'])!=files:
        raise SystemExit('mutation inventory mismatch')
    actual = inputs()
    if actual != data['inputs']:
        old, new = data['inputs']['sha256'], actual['sha256']
        changed = sorted(p for p in old.keys()|new.keys() if old.get(p)!=new.get(p))
        raise SystemExit(f'stale mutation inputs (compiler, joined K or files): {changed}')
    totals = audit(archive,files)
    for name in files:
        if not current(name,data):
            raise SystemExit('stale mutation archive: '+name)
        totals[name].update(data['files'][name]['fingerprint'])
    return dict(manifest_sha256=digest(manifest.read_bytes()),files=totals)


def seal(directory, name):
    report=directory/(name+'.tsv')
    rows=report.read_text().splitlines()
    if rows[0].split('\t')[-2]=='seconds':
        report.write_text(''.join('\t'.join(row.split('\t')[:6]+row.split('\t')[7:])+'\n' for row in rows))
    print(audit(directory,[name]))
    log=(directory/(name+'.log')).read_text()
    entry=dict(fingerprint=fingerprint(name,directory))
    if 'the whole command ran on the other 0' not in log:
        entry['fallback_sha256']=digest(recorded().encode())
    (directory/(name+'.json')).write_text(json.dumps(entry,indent=2)+'\n')


def publish(directory, selected, data):
    entries=data.get('files',{})
    for name in selected:
        row=json.loads((directory/(name+'.json')).read_text())
        if row['fingerprint']!=fingerprint(name,directory):
            raise SystemExit('stale scratch report: '+name)
        entries[name]=row
    for name in set(files)-set(selected):
        if not current(name,data):
            raise SystemExit('sweep required: '+name)
    for name in selected:
        shutil.copy(directory/(name+'.tsv'),archive)
    manifest.write_text(json.dumps(dict(inputs=inputs(),files=entries),sort_keys=True,indent=2)+'\n')
    verify_archive(files)


if __name__ == '__main__':
    action,*args=sys.argv[1:]
    data=json.loads(manifest.read_text())
    if action=='changed':
        print(*[name for name in files if not current(name,data)])
    elif action=='current':
        sys.exit(0 if current(args[0],data) else 1)
    elif action=='seal':
        seal(Path(args[0]),args[1])
    elif action=='publish':
        publish(Path(args[0]),args[1:],data)
    elif action=='verify':
        print(verify_archive(files)['manifest_sha256'])
    else:
        raise SystemExit('unknown mutation action')
