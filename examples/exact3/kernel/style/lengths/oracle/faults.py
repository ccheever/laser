"""Compile independent faults together, sharing the immutable Rust answers."""
from pathlib import Path
import csv, hashlib, json, os, re, sys
import run as group
from focus import decl, identifiers

here=group.here

def digest(data):
    return hashlib.sha256(data).hexdigest()

def suite(body,fixture):
    # The normal laser test splits the same records into groups of 24
    # to bound Pilot fuel. Wasm can visit the whole stream in one call.
    replay=(here/'replay.lsrk').read_text()
    assert fixture.startswith(replay)
    chunks=re.findall(r'return ks_replay_lengths\(b"([^"]+)"\)',fixture)
    assert chunks
    import sample
    return body+'\n'+replay+sample.extra()+'\n', 'const KS_LEN_CORPUS: Slice[u8]=b"'+''.join(chunks)+'"\n'

def independent(text,fault,production):
    # Duplicate only the changed function and its transitive callers.
    # Each variant calls the unmodified declarations for everything else.
    name,old,new=fault
    matches=list(decl.finditer(text))
    parts={m[1]:text[m.start():matches[i+1].start() if i+1<len(matches) else len(text)]
           for i,m in enumerate(matches)}
    targets=[m[1] for m in matches if m.start()<len(production) and old in parts[m[1]]]
    assert len(targets)==1 and production.count(old)==1 and old!=new,(name,targets)
    parts[targets[0]]=parts[targets[0]].replace(old,new)
    changed=set(targets)
    calls={k:identifiers(v) for k,v in parts.items() if 'fn ' in v[:40]}
    while True:
        extra={k for k,v in calls.items() if v&changed}-changed
        if not extra: break
        changed.update(extra)
    assert 'ks_replay_lengths' in changed or any(k.startswith('test_ks_len') for k in changed),name
    renames={k:'ks_fault_'+name+'_'+k for k in changed}
    pattern=re.compile(r'\b('+'|'.join(sorted(changed))+r')\b')
    def rewrite(v):
        return pattern.sub(lambda m:renames[m[1]],v.replace('@export_abi\n',''))
    return '\n'.join(rewrite(v) for k,v in parts.items() if k in changed),renames

def wrapper(name,renames,private):
    s=f'\n@export_abi\nfn test_ks_fault_{name}() -> bool:\n\tfacets fuel\n'
    for k in private:
        s+=f'\tif not {renames.get(k,k)}(): return false\n'
    return s+'\treturn '+renames.get('ks_replay_lengths','ks_replay_lengths')+'(KS_LEN_CORPUS)\n'

def verify(c,body,fixture):
    text,corpus=suite(body,fixture)
    private=[m[1] for m in decl.finditer(text) if m[1].startswith('test_ks_len')]
    assert len(private)>=10
    with (here/'mutations.tsv').open() as stream:
        changes=list(csv.reader(stream,delimiter='\t'))
    assert len(changes)==len({r[0] for r in changes})>0
    refused=[]
    receipts=[]
    root=c.work/'lengths-faults'
    root.mkdir(exist_ok=True,parents=True)
    identity=Path(c.laser).read_bytes()+(here/'faults.mjs').read_bytes()+Path(__file__).read_bytes()
    prefix=digest(identity)
    for i in range(0,len(changes),16):
        batch=changes[i:i+16]
        source=text+corpus+wrapper('control',{},private)
        for fault in batch:
            code,renames=independent(text,fault,body)
            source+=code+wrapper(fault[0],renames,private)
        path=root/f'batch{i}.lsrk'
        wasm=path.with_suffix('.wasm')
        cache=path.with_suffix('.json')
        fingerprint=digest((prefix+source).encode())
        receipt=json.loads(cache.read_text()) if cache.exists() else {}
        if receipt.get('sha256')!=fingerprint:
            path.write_text(source)
            proof=json.loads(c.run(c.laser,'build',path,'--lean','--target=wasm32','-o',wasm,'--json'))
            assert proof['ok'] and proof['verification_mode']=='lean4'
            result=json.loads(c.run('node',Path('lengths/oracle/faults.mjs'),wasm))
            receipt=dict(sha256=fingerprint,results=result,commands=c.stage['commands'][-2:])
            cache.write_text(json.dumps(receipt))
        statuses=receipt['results']
        assert set(statuses)=={f[0] for f in batch}|{'control'}
        assert statuses['control']=='pass'
        missed=[n for n in statuses if n!='control' and statuses[n]=='pass']
        assert not missed,missed
        receipts.append(receipt)
        refused.extend(row[0] for row in batch)
        print(len(refused),'of',len(changes),'changes refused',flush=True)
    return dict(refused=refused,wasm_mutations=receipts)

if __name__=='__main__':
    import check as c
    c.work=c.target/'lengths-run'
    print(len(verify(c,group.code(),group.tests())['refused']))
