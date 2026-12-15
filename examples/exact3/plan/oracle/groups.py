"""One production source list, separate scratch checkouts for writers' checks."""
from concurrent.futures import ThreadPoolExecutor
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
    # The topology helpers precede the groups they support. Validation,
    # edits, design and diagnostics consume the code, value and text APIs.
    if 'semantics' in landed():
        early=[p for p in paths if p.parent.name=='semantics' and
               p.stem in ('paths','sources','components','topology')]
        paths=[p for p in paths if p not in early]
        at=next(i for i,p in enumerate(paths) if p.parent.name in ('code','values','texts','semantics'))
        paths[at:at]=early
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

def checks(work,names=None):
    # Every writer now declares its reader, wire and text dependencies.
    # Keep the source and launcher bytes intact. Only the receipts change.
    shadow = work/'group-lane'
    root = shadow/'laser/examples/exact3/plan'
    shutil.copytree(src,root)
    env = dict(os.environ,LANE_ROOT=str(shadow))
    env.setdefault('EXACT3_PIN',(Path(env['KPORT'])/'exact3-pin').read_text().strip())
    (shadow/'scratch').mkdir()
    pin = Path(os.environ['KPORT'])/'compiler-pin'
    binary = Path(shutil.which(os.environ['LASER']))
    def check_group(group):
        check = root/group/'check.sh'
        if not check.is_file():
            return dict(pending='no check.sh landed')
        receipt = check.with_name('evidence.json')
        receipt.unlink(missing_ok=True)
        print('Checking',group,flush=True)
        before = pin.read_text().strip()
        digest = hashlib.sha256(binary.read_bytes()).hexdigest()
        child=env.copy()
        if group=='schema':
            # Switching a text definition between public and private can
            # otherwise link an older object with stale public symbols.
            key=hashlib.sha256((check.parent/'oracle/check.py').read_bytes()).hexdigest()
            cache=Path(env['LASER_CACHE_DIR'])/'plan-schema'/key
            cache.mkdir(parents=True,exist_ok=True)
            child['LASER_CACHE_DIR']=str(cache)
        test = subprocess.run(['bash','check.sh'],cwd=check.parent,env=child,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(group+'.log')).write_text(test.stdout)
        record = dict(command='bash '+group+'/check.sh',exit=test.returncode)
        assert before==pin.read_text().strip() and digest==hashlib.sha256(binary.read_bytes()).hexdigest(),group
        record.update(compiler_pin=before, compiler_sha256=digest, rustc=os.environ['PLAN_TOOLCHAIN'])
        if group in ('semantics','texts') and not test.returncode:
            lines=test.stdout.strip().splitlines()
            receipt=(Path(lines[0])/'evidence.json' if group=='texts' else Path(lines[-1])).resolve()
            assert receipt.name=='evidence.json' and receipt.is_relative_to(Path(env['TMPDIR']).resolve())
            assert receipt.is_file()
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
        print('Finished',group,'exit',test.returncode,flush=True)
        return record

    # The writers keep separate scratch directories and receipts.
    # Preserve source order in the report even when the checks overlap.
    workers=int(env.get('PLAN_GROUP_JOBS','1'))
    if workers not in (1,2):
        raise ValueError('PLAN_GROUP_JOBS must be 1 or 2')
    if names is None:
        names=landed()
    assert set(names)<=set(landed())
    with ThreadPoolExecutor(max_workers=workers) as pool:
        return dict(zip(names,pool.map(check_group,names)))

def supported_files(name, receipt):
    assert receipt['ok'],name
    return receipt.get('files',{})

def assignment():
    owners={}
    with (src/'GROUPS.tsv').open() as f:
        for group in csv.DictReader(f,delimiter='\t'):
            for key in group['paths'].split(','):
                assert key not in owners,key
                owners[key]=group['group']
    assert len(owners)==41
    return owners

def aggregate(results, files, output=None):
    path = src/'aggregate.csv'
    with path.open() as f:
        rows = {r['rust_path']:r for r in csv.DictReader(f)}
    owners=assignment()
    assert rows.keys()==owners.keys()
    rust=Path(os.environ['RUST_TREE'])
    # The assignment includes the final empty field. Writer files use
    # wc -l. Validate each against the original bytes at the pin.
    with (src/'coverage.csv').open() as f:
        lead=list(csv.DictReader(f))
    assert len(lead)==len({k for k in owners if owners[k]=='lead'})
    assert {r['rust_path'] for r in lead}=={k for k in owners if owners[k]=='lead'}
    for r in lead:
        key=r['rust_path']
        assert int(r['rust_lines'])==(rust/key).read_bytes().count(b'\n')
        rows[key]=dict(r,rust_lines=rows[key]['rust_lines'])
    seen=set()
    for name,r in results.items():
        if 'pending' in r:
            continue
        assert 'failure' not in r,name
        receipt=r['evidence']
        with (src/name/'coverage.csv').open() as f:
            for row in csv.DictReader(f):
                key = row['rust_path']
                assert owners[key]==name and key not in seen,(name,key)
                seen.add(key)
                if int(row['rust_lines'])+1==int(rows[key]['rust_lines']):
                    # Some writers count LF characters, the brief counts
                    # LF-separated fields. Permit only a final empty field.
                    data=(Path(os.environ['RUST_TREE'])/key).read_bytes()
                    assert data.endswith(b'\n') and data.count(b'\n')==int(row['rust_lines']),key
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
