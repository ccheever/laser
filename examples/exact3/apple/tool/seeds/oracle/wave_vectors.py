import hashlib,json,lzma,os,subprocess
from pathlib import Path
from bootstrap import w,tree
from wave import frame,recording
from replay import lit

def snapshot():
    trace=w/'wave'
    read=lambda p: p.read_bytes().decode()
    data={p.name:read(p) for p in (trace/'seen').iterdir()}
    rows=[]
    for name,digest,edits,start in map(json.loads,(trace/'inputs.jsonl').read_text().splitlines()):
        if start not in data:
            for src in (tree/'apple/swift').glob('*.swift'):
                raw=src.read_bytes()
                if hashlib.sha256(raw).hexdigest()==start:
                    data[start]=raw.decode()
                    break
        assert start in data, (name,digest,start)
        rows.append([name,start,edits,digest])
    return dict(sources=data,observations=rows)

def check_waves(env):
    # The recording is also portable to hosts without a simulator.
    frozen=recording(tree)
    source=(w/'seeds.lsrk').read_text()
    for h,s in frozen['sources'].items():
        assert hashlib.sha256(s.encode()).hexdigest()==h
        source+=f'\nconst swift_{h}: Slice[u8]={lit(s)}\n'
    seen=set()
    for name,start,edits,end in frozen['observations']:
        if (start,end) in seen: continue
        seen.add((start,end))
        result=frozen['sources'][end]
        capacity=max(len(frozen['sources'][start].encode()),len(result.encode()))+4096
        source+=f'''
pub fn test_wave_{len(seen)}() -> bool:
	var bytes: FixedArray[u8,{capacity}]=fixed_new()
	let n=at_seed_registry_apply_to_source(data: {lit(frame(edits))}, file: b"swift", source: swift_{start}, seed: b"", only: false, edit dst: bytes.as_mut_slice())
	return n=={len(result.encode())} and bytes.as_slice().eq_at(0,swift_{end})
'''
    (w/'swift_inputs.lsrk').write_text(source)
    command=['test','swift_inputs.lsrk','--pilot-fuel','200000000','--json']
    result=json.loads(subprocess.check_output([env['LASER'],*command],cwd=w,env=env))
    assert result['ok'] and result['passed']==len(seen) and len(result['arms'])==3
    changed={(a,b) for _,a,rows,b in frozen['observations'] if rows}
    result.update(edited_pairs=len(changed),identity_pairs=len(seen-changed),observations=len(frozen['observations']),
                  hunks=sum(len(rows) for _,_,rows,_ in frozen['observations']))
    result['command']='laser '+' '.join(command)
    wasm=['build','swift_portable.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','swift.wasm']
    (w/'swift_portable.lsrk').write_text(source.replace('\npub fn test_', '\n@export_abi\npub fn test_'))
    subprocess.run([env['LASER'],*wasm],env=env,cwd=w,check=True)
    ran=int(subprocess.check_output(['node',Path('oracle/wasm.js').resolve(),'swift.wasm',str(len(seen))],cwd=w,text=True))
    assert ran==len(seen)
    result['wasm']=dict(command='laser '+' '.join(wasm)+' && node oracle/wasm.js swift.wasm '+str(ran),passed=ran)
    (w/'wave-tests.json').write_text(json.dumps(result,indent=2))
    return result
