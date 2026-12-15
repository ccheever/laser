"""Run the unmodified generator selected by Cargo on input variants."""
import copy
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import sys

rust = Path(os.environ['RUST_TREE'])
out = Path.cwd()
p = subprocess.run(['cargo','build','--release','--offline','--locked','-p','exact-plan','--message-format=json'],
                   cwd=rust,check=True,capture_output=True,text=True)
for line in p.stdout.splitlines():
    m=json.loads(line)
    if 'exact-plan' not in m.get('package_id',''):
        continue
    if m['reason']=='compiler-artifact' and 'custom-build' in m['target']['kind']:
        exe=Path(m['executable'] or m['filenames'][0])
    if m['reason']=='build-script-executed':
        original=Path(m['out_dir'])

table = (rust/'plan/tables/collection.json').read_bytes()
fmt = (rust/'plan/tables/format.json').read_bytes()
kernel = (rust/'kernel/tables/schema.json').read_bytes()
base = json.loads(table)
root = out/'fixture'
(root/'plan/tables').mkdir(parents=True)
(root/'kernel/tables').mkdir(parents=True)
(root/'plan/tables/format.json').write_bytes(fmt)
(root/'kernel/tables/schema.json').write_bytes(kernel)
names = ['account_collection.rs','paged_collection.rs','collection.rs']
rows = []

def run(label, value, ok=True, family='account'):
    data=value if isinstance(value,bytes) else json.dumps(value,ensure_ascii=False,separators=(',',':')).encode()
    idx=len(rows)
    target=out/f'case-{idx}'
    target.mkdir()
    (root/'plan/tables/collection.json').write_bytes(data)
    (target/'input.bin').write_bytes(data)
    child=subprocess.run([exe],cwd=root/'plan',env={**os.environ,'OUT_DIR':str(target)},capture_output=True)
    (target/'stderr.log').write_bytes(child.stderr)
    assert (child.returncode==0)==ok,(label,child.stderr[-500:])
    digests={}
    if ok:
        for name in names:
            content=(target/name).read_bytes()
            if idx==0:
                assert content==(original/name).read_bytes()
            digests[name]=hashlib.sha256(content).hexdigest()
    rows.append(dict(label=label,ok=ok,family=family,input=hashlib.sha256(data).hexdigest(),output=digests))

run('pinned',table)
rng=random.Random(0xacc07)
for n in [1, 255, *[rng.randrange(256) for _ in range(5)]]:
    t=copy.deepcopy(base)
    t['account_origin_policies']['keep_sealed']=n
    if n & 1:
        t['account_origin_frame'][1:]=t['account_origin_frame'][1:][::-1]
    run(f'policy-{n}',t)
for key, value in [
    ('account_origin_policies',{}),
    ('account_origin_policies',{'keep_sealed':256}),
    ('account_origin_policies',{'keep_sealed':-1}),
    ('account_origin_policies',{'other':0}),
    ('account_origin_policies',{'keep_sealed':1,'other':2}),
    ('account_origin_frame',['digest:u64','settings:bytes32','settings:bytes32']),
    ('account_origin_frame',['digest:u32','settings:bytes32','origin_envelope:bytes32']),
    ('account_origin_frame',['digest:u64','settings:bytes32']),
    ('account_origin_frame',['digest:u64','settings:bytes32','other:bytes32']),
    ('account_origin_part',[{'name':'bad','codec':'unknown'}]),
]:
    run(key,{**base,key:value},False)
for key,value in [
    ('magic','ABCD'),('origin',99),('served_extended_order',12),('collection_each',250),
    ('operations',['Put','Remove','Add']),('served_paged_kinds',{'link':5,'body_cursor':8}),
    ('served_paged_frame',['digest:u64','served_envelope:bytes32','settings:bytes32']),
    ('served_extended_part',[]),('site',list(reversed(base['site']))),
]:
    run(key,{**base,key:value},True,'all')
for key,value in [
    ('magic','EXPL'),('magic','bad'),('collection_each',0),('origin',2),('key_ascending',1),
    ('operations',[]),('frame',[]),('declaration_prefix',['count:u8','other']),
    ('served_paged_kinds',{'link':5,'body_cursor':5}),
    ('served_paged_frame',['digest:u64','settings:bytes32','settings:bytes32']),
    ('site',[{'name':'x','codec':'bad'}]),
]:
    run(key,{**base,key:value},False,'all')
# Shape, single-byte bounds, field form, and operation ordinal limits.
for key,value,ok in [
    ('collection_each',2,False),('collection_each',3,True),('collection_each',256,False),
    ('operations',['Op'],True),('operations',[f'Op{n}' for n in range(256)],True),
    ('operations',[f'Op{n}' for n in range(257)],False),('operations',[1],False),
    ('served_extended_part',None,False),('site',None,False),
    ('served_paged_kinds',{'link':1},False),
    ('served_paged_kinds',{'link':0,'other':1},False),
    ('served_paged_kinds',{'link':0,'body_cursor':255},True),
    ('served_paged_kinds',{'link':0,'body_cursor':256},False),
    ('served_paged_frame',['digest:u64','other','settings:bytes32'],False),
    ('account_origin_policies',{'keep_sealed':0},True),
    ('account_origin_part',[{'name':'counter','codec':'u16'}],True),
    ('account_origin_part',[{'name':'x','codec':'u32'},{'name':'y','codec':'f64'}],True),
    ('account_origin_part',[{'codec':'u8'}],False),
    ('declaration',[{'name':'test'}],False),('declaration_prefix',[],False),
    ('frame',['digest:u64','declarations:bytes32','body:bytes32','extra'],False),
    ('magic','ABé',False),('magic',None,False),('other',1,False),
    ('_note','extra',False),
]:
    run(f'{key}-{len(rows)}',{**base,key:value},ok,'all')
for key in sorted(base):
    run('missing-'+key,{k:v for k,v in base.items() if k!=key},False,'all')
for value in [b'',b'null',b'[]',table[:-3],table+b'x']:
    run('bad-json-or-root',value,False,'all')
(out/'cases.json').write_text(json.dumps(rows,indent=2)+'\n')
print(f'{len(rows)} schemas, {sum(r["ok"] for r in rows)} accepted')

# The upstream kernel loan is independent of collection declarations.
# Invoke the same binary on each candidate. Keep the emitted suffix.
source=json.loads(kernel)
def project(rows,names):
    return [{key:row[key] for key in ('id','name','kind') if key in row}
            for row in rows if row['name'] in names]
model=dict(nodeTypes=project(source['nodeTypes'],['List']),
           props=project(source['props'],['virtualized','estimatedItemHeight']))
model['props'].sort(key=lambda row:row['name'],reverse=True)
assert [r['name'] for r in model['props']]==['virtualized','estimatedItemHeight']
(root/'plan/tables/collection.json').write_bytes(table)
checks=[]
def probe(label,candidate,ok):
    target=out/f'kernel-{len(checks)}'
    target.mkdir()
    raw=candidate if isinstance(candidate,bytes) else json.dumps(candidate,separators=(',',':')).encode()
    (root/'kernel/tables/schema.json').write_bytes(raw)
    child=subprocess.run([exe],cwd=root/'plan',env={**os.environ,'OUT_DIR':str(target)},capture_output=True)
    (target/'stderr.log').write_bytes(child.stderr)
    assert (child.returncode==0)==ok,(label,child.stderr[-500:])
    suffix=b''
    if ok:
        emitted=(target/'collection.rs').read_bytes()
        suffix=emitted[emitted.index(b'const LIST_NODE:'):]
        if not checks:
            assert emitted==(original/'collection.rs').read_bytes()
    checks.append(dict(label=label,ok=ok,raw=raw.hex(),suffix=suffix.hex()))
probe('projection',model,True)
for section,index,limit in [('nodeTypes',0,255),('props',0,65535),('props',1,65535)]:
    for value in (0,limit,limit+1,-1,None,'1'):
        candidate=copy.deepcopy(model)
        candidate[section][index]['id']=value
        probe(f'{section}-{index}-{value}',candidate,value in (0,limit))
    candidate=copy.deepcopy(model)
    del candidate[section][index]
    probe(f'{section}-{index}-missing',candidate,False)
    if section=='props':
        candidate=copy.deepcopy(model)
        candidate[section][index]['kind']='string'
        probe(f'{section}-{index}-kind',candidate,False)
probe('syntax',b'{',False)
probe('root',b'[]',False)
(root/'kernel/tables/schema.json').write_bytes(kernel)
(out/'kernels.json').write_text(json.dumps(checks,indent=2)+'\n')
print(f'{len(checks)} kernel inputs, {sum(r["ok"] for r in checks)} accepted')
