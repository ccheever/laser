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
            'schema':'cursor hash json digest codec emit typed validate runtime descriptors constants vocab rust generate wire rows',
            'values':'slots scalar page shared text value encode',
            'code':'patch layout bytecode decode check_code asm unsettled page number generate owner',
            'texts':'hour requests common strings locales plural message audit surface api',
        }.get(group,'').split()
        if priority and not (folder/'order').is_file():
            files.sort(key=lambda p:priority.index(p.stem) if p.stem in priority else len(priority))
        paths.extend(files)
        if group=='schema':
            paths.extend(sorted((src/'generated').glob('*.lsrk')))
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

def combine_schema_rows():
    return (src/'schema/wire.lsrk').read_text()+'\n'+(src/'schema/rows.lsrk').read_text()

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
    pin = Path(os.environ['KPORT'])/'compiler-pin'
    binary = Path(shutil.which(os.environ['LASER']))
    for group in landed():
        check = root/group/'check.sh'
        if not check.is_file():
            result[group] = dict(pending='no check.sh landed')
            continue
        client = (check.parent/'oracle/check.py')
        driver = client.read_text() if client.exists() else ''
        include_text = '../reader' in driver and not re.search(r'base/(?:[0-9]+/)?text',driver) and 'text.lsrk' not in driver
        if group=='schema' and "rows = join('../types','../entry','../reader'" in driver:
            include_text = True
        include_wire = group=='semantics' and "join('../schema/rows','oracle/typed')" in driver
        if include_wire:
            assert (src/'semantics/oracle/typed.lsrk').read_bytes()==(src/'generated/typed.lsrk').read_bytes()
            (root/'schema/rows.lsrk').write_text(combine_schema_rows())
        body = (src/'reader.lsrk').read_text()
        if include_text:
            # Schema links the generator and row reader into the same
            # executable. Only the generator exports the base text ABI.
            text = (src/'vendor/base/text.lsrk').read_text()
            if group=='schema':
                text = text.replace('@export_abi\npub fn base_', 'fn base_')
            body = text+'\n'+body
        (root/'reader.lsrk').write_text(body)
        script = re.sub(r'(?m)^[ \t]*(?:source|\.)\s+[^\n]*lane-env\.sh["\x27]?[ \t]*$', ':',check.read_text())
        script = '\n'.join(['#!/usr/bin/env bash',f'export LANE_ROOT="{shadow}"',script])
        check.write_text(script)
        receipt = check.with_name('evidence.json')
        receipt.unlink(missing_ok=True)
        print('Checking',group,flush=True)
        before = pin.read_text().strip()
        digest = hashlib.sha256(binary.read_bytes()).hexdigest()
        test = subprocess.run(['bash','check.sh'],cwd=check.parent,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(group+'.log')).write_text(test.stdout)
        record = dict(command='bash '+group+'/check.sh',exit=test.returncode,reader_includes_text=include_text,
                      reader_private_text=include_text and group=='schema')
        assert before==pin.read_text().strip() and digest==hashlib.sha256(binary.read_bytes()).hexdigest(),group
        record.update(compiler_pin=before, compiler_sha256=digest, rustc=os.environ['PLAN_TOOLCHAIN'],
                      rows_include_wire=include_wire)
        result[group]=record
        if receipt.is_file():
            body = receipt.read_text().replace(str(shadow),'$GROUP_LANE').replace(str(work),'$WORK')
            for key in ['PLAN_RUSTC','LASER','RUST_TREE','CARGO_TARGET_DIR','LASER_CACHE_DIR','TMPDIR']:
                if os.environ.get(key):
                    body = body.replace(os.environ[key],'$'+key)
            record['evidence'] = json.loads(body)
            if group=='schema' and not test.returncode:
                generated = Path(test.stdout.splitlines()[0])
                assert generated.is_relative_to(Path(os.environ['TMPDIR']))
                record['generated'] = {}
                for name in ['typed.lsrk','constants.lsrk']:
                    data = (generated/name).read_bytes()
                    assert data==(src/'generated'/name).read_bytes(),name
                    record['generated'][name] = hashlib.sha256(data).hexdigest()
            if group=='code' and not test.returncode:
                projection=(src/'code/layout.lsrk').read_text()
                data=bytes.fromhex(''.join(re.findall(r'\\x([a-f0-9]{2})',projection)))
                record['snapshot']=dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
                fresh = record['evidence']['vectors']['layout']
                if any(fresh[k]!=v for k,v in record['snapshot'].items()):
                    record['failure']='layout.lsrk differs from plan_write_check_code'
        if test.returncode or not record.get('evidence',{}).get('ok'):
            record['failure'] = test.stdout[-1800:]
            print(group,record['failure'],flush=True)
    return result

def supported_files(name, receipt):
    if name!='semantics' or 'files' in receipt:
        return receipt.get('files',{})
    # Older semantics receipts label their suites by function family.
    assert receipt['ok'] and receipt['native_chain']==20000
    expected={'paths':84, 'components':72}
    if 'validation' in receipt or 'words' in receipt:
        expected={'paths':84, 'words':66, 'validation':27, 'components':72}
    for family,count in expected.items():
        assert receipt[family]==count,family
    passed=[r for r in receipt['rungs']['2'] if r.get('passed')]
    assert [r['passed'] for r in passed]==list(expected.values())
    assert all(set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'} for r in passed)
    assert [(r['passed'],r['ignored']) for r in receipt['rungs']['3']]==[(164,3),(28,0)]*2
    return {'plan/src/lib.rs':3,'plan/src/components.rs':3}

def aggregate(results, files, output=None):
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
                if name=='semantics' and (key,row['rust_lines']) in (
                        ('plan/src/lib.rs','1499'),('plan/src/components.rs','244')):
                    # This writer counted lines, the assignment counts LF-separated fields.
                    assert int(row['rust_lines'])+1==int(rows[key]['rust_lines'])
                    row['rust_lines']=rows[key]['rust_lines']
                assert row['rust_lines']==rows[key]['rust_lines'] and row['kind']==rows[key]['kind']
                if row['status']=='untouched':
                    continue
                # Group authors may hold back a claim even after their
                # replay succeeds. Never promote it from receipt data.
                if key in files and int(row['rung'])<files[key]:
                    continue
                allowed=supported_files(name,receipt)
                assert int(row['rung'])<=allowed.get(key,0),(key,row,allowed)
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
                if key=='plan/src/lib.rs':
                    paths.insert(0,'types.lsrk')
                row['k_paths']=' '.join(dict.fromkeys(paths))
                rows[key]=row
    with (output or path).open('w') as f:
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
