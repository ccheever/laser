"""Audit the coordinator handoff and exercise native imports independently of the ABI build."""
import csv, hashlib, json, re, shutil
from pathlib import Path

def audit(tree,work,run,laser):
    def rows(name,d=','):
        with Path(name).open() as f:
            return list(csv.DictReader(f,delimiter=d))
    ledger=rows('inventory.csv')
    groups=rows('GROUPS.tsv','\t')
    owned={}
    for g in groups:
        assert g['ready'] in ('yes','no') and g['state'] in ('lead','done','open')
        if g['needs']!='-': assert set(g['needs'].split(','))<=owned.keys(),g['group']
        paths=g['paths'].split(',')
        assert g['group'] not in owned and len(paths)==len(set(paths))
        owned[g['group']]=set(paths)
    refs={str(p.relative_to(tree)) for p in (tree/'game/3d').rglob('*.rs') if 'target' not in p.parts}
    assert refs==set.union(*owned.values())=={r['rust_path'] for r in ledger}
    assert len(refs)==len(ledger)==sum(map(len,owned.values()))==142
    lines=0
    for r in ledger:
        path=r['rust_path']
        assert path in owned[r['group']]
        count=len((tree/path).read_bytes().splitlines())
        assert count==int(r['rust_lines']),(path,count)
        lines+=count
    assert lines==37373
    # Each writer publishes one ledger. Join by original path and refuse
    # foreign rows, duplicates and changes to the frozen assignment.
    inventory={r['rust_path']:r for r in ledger}
    published={}
    for g in groups:
        name=g['group']
        path=Path('coverage.csv') if name=='values' else Path(name)/'coverage.csv'
        if not path.exists():
            assert g['state']!='done' and not (path.parent/'check.sh').exists(),path
            continue
        batch=rows(path)
        paths={r['rust_path'] for r in batch}
        assert paths==owned[name] and len(batch)==len(paths),(str(path),paths^owned[name])
        for r in batch:
            at=inventory[r['rust_path']]
            assert all(r[k]==at[k] for k in ('rust_lines','kind')),(str(path),r)
            if r['k_paths']:
                assert all((path.parent/p).is_file() for p in r['k_paths'].split()),r
        published[name]=dict(files=len(batch),lines=sum(int(r['rust_lines']) for r in batch))
    vendor=Path('vendor/sources.sha256').read_text().splitlines()
    for rec in vendor:
        digest,path=rec.split('  ')
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest,path
    assert len(vendor)==len(list(Path('vendor').rglob('*.lsrk')))
    digest=hashlib.sha256(Path('types.lsrk').read_bytes()).hexdigest()
    assert digest=='a8554a6b0ed1e11a251645767d45c769cc68e98d27e10aa93a603a1a45d67520'
    shutil.copy('types.lsrk',work)
    text=Path('types.lsrk').read_text()
    records=re.findall(r'(?m)^pub record (\w+):\n((?:\t[^\n]+\n)+)',text)
    tests=['from "types.lsrk" import '+', '.join(n for n,_ in records)]
    producer=tests.copy()
    tests.append('from "records.lsrk" import '+', '.join('send_'+n+', put_'+n for n,_ in records))
    fields=0
    for name,body in records:
        names=re.findall(r'\t(\w+): \w+',body)
        fields+=len(names)
        init=', '.join(f'{k}: {i}' for i,k in enumerate(names,1))
        # Read every position in the consumer, then cross a real module
        # boundary in both directions. Mutate a private copy in the producer.
        read=' and '.join(f'v.{k}=={i} and r.{k}=={i+1}' for i,k in enumerate(names,1))
        edits='\n'.join(f'\tcopy.{k}=copy.{k}+1' for k in names)
        producer.append(f'pub fn send_{name}(value: {name}) -> {name}:\n\tvar copy=value\n{edits}\n\treturn copy')
        assign='\n'.join(f'\tdst[{i}]=as_u32(value.{k})\n\tvalue.{k}=value.{k}+1' for i,k in enumerate(names))
        check=' and '.join(f'w[{i}]=={i+1} and t.{k}=={i+2}' for i,k in enumerate(names))
        producer.append(f'pub fn put_{name}(edit value: {name}, edit dst: Slice[u32]) -> bool:\n\trequires dst.len>={len(names)}\n{assign}\n\treturn true')
        tests.append(f'@export_abi\npub fn test_g3_schema_{name}() -> bool:\n\tlet v={name}({init})\n\tlet r=send_{name}(v)\n\tvar t=v\n\tvar w: FixedArray[u32,{len(names)}]=fixed_new()\n\tif not put_{name}(edit value: t, edit dst: w.as_mut_slice()): return false\n\treturn {read} and {check}')
    (work/'records.lsrk').write_text('\n'.join(producer)+'\n')
    assert fields==502 and len(records)==91
    (work/'schema.lsrk').write_text('\n'.join(tests)+'\n')
    r=json.loads(run(laser,'test','schema.lsrk','--json'))
    assert r['ok'] and r['passed']==91 and len(r['arms'])==3
    run(laser,'build','schema.lsrk','--release','--target=wasm32','--lean','-o','suite.wasm')
    names=['laser_test_g3_schema_'+name for name,_ in records]
    run('node',Path('oracle/wasm.mjs').resolve(),*names)
    return dict(wasm_records=len(names),files=len(ledger),lines=lines,groups=len(groups),lead=len(owned["values"]),published=published,vendor_files=len(vendor),
                sha256=digest,fields=fields,records_tested=r['passed'],cross_file_roundtrips=len(records),cross_file_edits=len(records),arms=r['arms'])
