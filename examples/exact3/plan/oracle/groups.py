"""One production source list, separate scratch checkouts for writers' checks."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1]
order = "schema envelopes code values texts semantics codec builder format collection account collection_tests launch".split()
lead = "types entry reader writer debug pool".split()

def landed():
    return [name for name in order if (src/name).is_dir()]

def sources():
    paths = [src/(part+'.lsrk') for part in lead]
    for group in landed():
        folder = src/group
        files = sorted(folder.glob('*.lsrk'))
        if (folder/'order').is_file():
            preferred = [folder/(part.removesuffix('.lsrk')+'.lsrk') for part in
                         (folder/'order').read_text().split() if not part.startswith('../')]
            files = [p for p in preferred if p in files] + [p for p in files if p not in preferred]
        priority={
            'schema':'cursor hash json digest codec emit typed validate generate rows',
            'values':'slots scalar page shared text value encode',
            'code':'layout bytecode decode check_code asm generate owner',
            'texts':'hour common strings locales plural message audit surface api',
        }.get(group,'').split()
        if priority and not (folder/'order').is_file():
            files.sort(key=lambda p:priority.index(p.stem) if p.stem in priority else len(priority))
        if group=='code' and not any('const PLAN_CODE_LAYOUT:' in f.read_text() for f in files):
            paths.append(src/'layout.lsrk')
        paths.extend(files)
    # Share byte-identical snapshots even when several groups vendor them.
    candidates = {}
    for folder in [src]+[src/g for g in landed()]:
        for path in sorted((folder/'vendor'/'base').rglob('*.lsrk')):
            candidates.setdefault(path.name,[]).append(path)
    chosen = {}
    text = '\n'.join(path.read_text() for path in paths)
    while True:
        names = set(re.findall(r'\bbase_\w+\b',text))
        add = []
        for name, options in candidates.items():
            if name in chosen:
                continue
            body = options[0].read_text()
            if names.intersection(re.findall(r'(?m)^(?:pub )?fn (base_\w+)\(',body)):
                if any(p.read_text()!=body for p in options):
                    raise ValueError(f'conflicting {name} snapshots: {options}')
                chosen[name] = options[0]
                add.append(body)
        if not add:
            break
        text += '\n'+'\n'.join(add)
    base_order = ["text","number","order","digest","codec","table","vector","json"]
    return sorted(chosen.values(),key=lambda p:base_order.index(p.stem))+paths

def combine(parts):
    joined=''.join(re.sub(r'(?m)^from .* import .*\n','',path.read_text())+'\n' for path in parts)
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',joined)
    duplicate={name for name in names if names.count(name)>1}
    missing=set(re.findall(r'\b((?:plan|base)_\w+)\(',joined))-set(names)
    if duplicate or missing:
        raise ValueError(f'joined definitions: duplicates {duplicate}, unresolved {missing}')
    return joined

def checks(work):
    # The checked-in launchers source author-specific paths. Run their
    # actual bodies on a scratch copy, with this lane's tools and oracle.
    rust = Path(os.environ['RUST_TREE'])
    shadow = work/'group-lane'
    root = shadow/'laser/examples/exact3/plan'
    shutil.copytree(src,root)
    # Earlier group scripts concatenate ../reader alone. Supply its
    # transitive text dependency in that scratch view for those clients.
    (shadow/'rust').symlink_to(rust,target_is_directory=True)
    (shadow/'scratch').mkdir()
    result = {}
    for group in landed():
        check = root/group/'check.sh'
        if not check.is_file():
            result[group] = dict(pending='no check.sh landed')
            continue
        client = (check.parent/'oracle/check.py')
        driver = client.read_text() if client.exists() else ''
        include_text = '../reader' in driver and 'vendor/base/' not in driver and 'base/text' not in driver and 'text.lsrk' not in driver
        body = (src/'reader.lsrk').read_text()
        if include_text:
            body = (src/'vendor/base/text.lsrk').read_text()+'\n'+body
        (root/'reader.lsrk').write_text(body)
        script = re.sub(r'(?m)^[ \t]*(?:source|\.)\s+[^\n]*lane-env\.sh["\x27]?[ \t]*$', ':',check.read_text())
        script = '\n'.join(['#!/usr/bin/env bash',f'export LANE_ROOT="{shadow}"',script])
        check.write_text(script)
        receipt = check.with_name('evidence.json')
        receipt.unlink(missing_ok=True)
        print('Checking',group,flush=True)
        test = subprocess.run(['bash','check.sh'],cwd=check.parent,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(group+'.log')).write_text(test.stdout)
        record = dict(command='bash '+group+'/check.sh',exit=test.returncode,reader_includes_text=include_text)
        result[group]=record
        if receipt.is_file():
            body = receipt.read_text().replace(str(shadow),'$GROUP_LANE').replace(str(work),'$WORK')
            for key in ['PLAN_RUSTC','LASER','RUST_TREE','CARGO_TARGET_DIR','LASER_CACHE_DIR','TMPDIR']:
                if os.environ.get(key):
                    body = body.replace(os.environ[key],'$'+key)
            record['evidence'] = json.loads(body)
            if group=='code' and src/'layout.lsrk' in sources() and not test.returncode:
                projection=(src/'layout.lsrk').read_text()
                data=bytes.fromhex(''.join(re.findall(r'\\x([a-f0-9]{2})',projection)))
                record['snapshot']=dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
                if record['snapshot']!=record['evidence']['vectors']['layout']:
                    record['failure']='layout.lsrk differs from plan_write_check_code'
            if group=='envelopes':
                (src/group/'evidence.json').write_text(body)
        if test.returncode or not record.get('evidence',{}).get('ok'):
            record['failure'] = test.stdout[-1800:]
            print(group,record['failure'],flush=True)
    return result

def aggregate(results, files):
    path = src/'coverage.csv'
    with path.open() as f:
        rows = {r['rust_path']:r for r in csv.DictReader(f)}
    assert len(rows)==41
    for name,r in results.items():
        if 'pending' in r:
            continue
        assert 'failure' not in r,name
        receipt=r['evidence']
        with (src/name/'coverage.csv').open() as f:
            for row in csv.DictReader(f):
                key = row['rust_path']
                assert row['rust_lines']==rows[key]['rust_lines'] and row['kind']==rows[key]['kind']
                if row['status']=='untouched':
                    continue
                # Group authors may hold back a claim even after their
                # replay succeeds. Never promote it from receipt data.
                if key in files and int(row['rung'])<files[key]:
                    continue
                assert int(row['rung'])<=receipt['files'].get(key,0),(key,row,receipt.get('files'))
                if int(row['rung'])>0:
                    if name=='envelopes':
                        # The root gate also checks K's outputs in the real Cargo build.
                        row['rung']='3'
                    files[key]=int(row['rung'])
                paths=[]
                for raw in row['k_paths'].split():
                    k=Path(raw)
                    if k.parts[0]!=name:
                        k=Path(name)/k
                    k=(src/k).resolve().relative_to(src)
                    assert (src/k).is_file(), k
                    paths.append(str(k))
                if key=='plan/build/check_code.rs' and 'snapshot' in r:
                    paths.append('layout.lsrk')
                row['k_paths']=' '.join(paths)
                rows[key]=row
    with path.open('w') as f:
        writer=csv.DictWriter(f, fieldnames=list(next(iter(rows.values()))),lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows.values())

if __name__ == '__main__':
    work = Path(tempfile.mkdtemp(dir=os.environ['TMPDIR'],prefix='join.'))
    print(work,flush=True)
    paths = sources()
    print([str(p.relative_to(src)) for p in paths],flush=True)
    (work/'all.lsrk').write_text(combine(paths))
    results = checks(work)
    (work/'groups.json').write_text(json.dumps(results,indent=2))
    print({name:r.get('exit') for name,r in results.items()})
