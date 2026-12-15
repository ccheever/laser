from collections import Counter
from pathlib import Path
import json,sys,subprocess,hashlib

def capture(base):
    file=base/'src/xtc_origin.rs'
    src=file.read_text()
    for name,args in [('merge','"merge",timestamp,*current,seq,hash'),('marker','"marker",kind,version')]:
        pos=src.index('{',src.index('fn '+name+'('))+1
        src=src[:pos]+'\n    xtc_observe(serde_json::json!(['+args+']));'+src[pos:]
    file.write_text(src+'\n'+Path(__file__).with_name('trace.rs').read_text())

    # The signer now performs the two merges internally. Observe its real
    # input and published result without introducing extra ABI calls.
    guard=base/'src/xtc_guard.rs'
    text=guard.read_text()
    before='    let tag = xtc::xtc_origin_signer('
    after='    *clock = live[4];'
    assert text.count(before)==text.count(after)==1
    text=text.replace(before,'    let initial = (*targets, *stamp);\n'+before)
    guard.write_text(text.replace(after,after+"""
    if std::env::var_os("XTC_ROTATION_INPUTS").is_some() {
        let proposed = floor.map(|f| ((f.targets_seq, f.targets_sha256),
                                     (f.timestamp_seq_floor, f.timestamp_sha256)));
        crate::xtc_origin::xtc_observe(serde_json::json!([
            "signer", mode, tag, initial, proposed, (*targets, *stamp)
        ]));
    }"""))

def reference(root,work,original,env,run):
    source=original/'toolchain/src'
    def body(file,name):
        text=(source/file).read_text()
        start=text.index('fn '+name+'(')
        return text[start:text.index('\n}',start)+2]+'\n'
    pub=(source/'trust_publish_origin.rs').read_text()
    marker=pub[pub.index('pub(super) const ACTIVE_MARKER_PREFIX:'):pub.index('pub(crate) fn active_marker_name')]
    (work/'reference.rs').write_text(body('lib.rs','refuse')+marker.replace('pub(super) ','')
        +''.join(body('trust_publish_origin.rs',n) for n in ['active_marker_name','prev_targets_name','ts_targets_name'])
        +''.join(body('trust_publish_floor.rs',n) for n in ['merge_targets_floor','merge_timestamp_floor']))
    (work/'main.rs').write_bytes(Path(__file__).with_name('main.rs').read_bytes())
    for f in ('Cargo.lock','Cargo.toml'):
        # Identical offline dependency set to the origin reference.
        s=(root/'origin/oracle'/f).read_text().replace('xtc-origin-oracle','xtc-rotation-oracle')
        (work/f).write_text(s.replace('reference/',str(original)+'/'))
    run(2,['cargo','build','--offline','--locked','--release','--jobs','1'],work,'reference.log',env)
    return Path(env['CARGO_TARGET_DIR'])/'release/xtc-rotation-oracle'

def verify(root,work,original,inputs,cases,env,meta,run,sha):
    two=meta['rungs']['2']
    rows=[json.loads(l) for l in inputs.read_text().splitlines()]
    by_test=Counter((name,row[0]) for name,row in rows)
    assert len(set(name for name,_ in rows))==7
    for suite in cases.values():
        for test,counts in suite['calls'].items():
            for op in ('marker','merge','signer'):
                assert by_test[test,op]==counts.get('xtc_origin_'+op,0),(test,op)
            assert by_test[test,'marker']>0
    exe=reference(root,work,original,env,run)
    def answer(data):
        result=subprocess.run([exe],input=data,capture_output=True,env=env,cwd=work)
        two['commands'].append(dict(command='xtc-rotation-oracle < inputs.jsonl',exit=result.returncode))
        if result.returncode:raise ValueError(result.stderr.decode()[-1000:])
        return result.stdout
    direct=[]
    internal={}
    signer_count=0
    for test,row in rows:
        if row[0]!='signer':
            direct.append((test,row))
            continue
        signer_count+=1
        _,mode,tag,initial,proposed,published=row
        if mode==0 or proposed is None or tag!=0:
            continue
        # A successful signer with a floor consumes both proposals. Replay
        # each through unmodified Rust, checking the final K floors too.
        for i in range(2):
            seq,digest=proposed[i]
            internal[len(direct)]=published[i]
            direct.append((test,['merge',bool(i),initial[i],seq,digest]))
    two.update(direct=len(direct)-len(internal),signer_calls=signer_count,
               signer_merges=len(internal),trace_sha256=sha(inputs))
    observations=answer(b''.join(json.dumps(r).encode()+b'\n' for r in direct))
    fixed=root/'rotation/oracle/vectors.jsonl'
    if sys.argv[1:]==['harvest']:fixed.write_bytes(observations)
    pinned=fixed.read_bytes()
    assert answer(pinned)==pinned
    fresh=[json.loads(l) for l in observations.splitlines()]
    seen=[json.loads(l) for l in pinned.splitlines()]
    assert len(fresh)==len(direct)
    for index,published in internal.items():
        name,row=fresh[index]
        assert name==direct[index][0] and row[5:]==[published,None],(name,index)
    by_test=Counter((t,r[0]) for t,r in direct)
    pinned_counts=Counter((t,r[0]) for t,r in seen)
    assert pinned_counts==by_test,(pinned_counts-by_test,by_test-pinned_counts)
    two.update(vectors=len(seen),live=len(fresh),sha256=sha(fixed),live_sha256=hashlib.sha256(observations).hexdigest())
    # None of the original merge calls offers a strictly older sequence.
    # Feed each kind of nonzero floor back with a rollback, an identical
    # retry and an equal-sequence hash conflict. Ask stock Rust to decide.
    controls=[]
    for ts in (False,True):
        value=next(r for _,r in seen if r[0]=='merge' and r[1]==ts and r[3]>0 and r[4])
        seq,digest=value[3:5]
        altered=digest.copy()
        altered[-1]^=1
        for n,h in [(seq-1,altered),(seq,digest),(seq,altered)]:
            controls.append(['control',['merge',ts,[seq,digest],n,h]])
    extra=answer(b''.join(json.dumps(r).encode()+b'\n' for r in controls))
    two['control_vectors']=[json.loads(l) for l in extra.splitlines()]
    assert len(two['control_vectors'])==6
    replay(root,work,env,meta,run,seen,fresh+two['control_vectors'])

def replay(root,work,env,meta,run,seen,fresh):
    sys.path.insert(0,str(root/'origin/oracle'))
    from emit import check_case
    two=meta['rungs']['2']
    body=(root/'origin/oracle/replay.lsrk').read_text().split('fn xtc_test_clock(')[0]
    source='\n'.join((root/'origin'/name).read_text() for name in ['floor.lsrk','labels.lsrk'])
    # Retain both runs. The original tests generate new signing keys.
    # Distinct inputs are compared on all three arms, including failures.
    unique=list(dict.fromkeys(check_case(row) for _,row in seen+fresh))
    for i,check in enumerate(unique):
        body+=f'\npub fn test_cut_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{check}\n'
    body+='\n@export_abi\npub fn xtc_rotation_tests() -> u32:\n\tfacets no_gc, fuel\n'
    for i in range(len(unique)):body+=f'\tif not test_cut_{i}(): return {i+1}\n'
    body+='\treturn 0\n'
    laser=env['LASER']
    file=work/'cuts.lsrk'
    file.write_text(source+'\n'+body)
    log=run(2,[laser,'test',file.name,'--pilot-fuel','50000000'],work,'cuts.log',env)
    assert f'{len(unique)}/{len(unique)} passed' in log,log[-350:]
    two['three_arm']=len(unique)
    two['replay_sha256']=hashlib.sha256(file.read_bytes()).hexdigest()
    (work/'cuts.js').write_text("""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('cuts.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
const st=m.laser_xtc_rotation_tests(p)
if(st)throw Error('trap '+st)
console.log(new DataView(m.memory.buffer).getUint32(p,true))
""")
    seeds=[('kind==0','kind==2'),('kind==1','kind==0'),('b".txt"','b".tx"'),
           ('if current[0]!=0:','if current[0]==0:'),('if hash.len==32:','if hash.len==31:'),
           ('current[1]=seq','current[1]=0'),('digest[i]=hash[i]','digest[i]=0')]
    two['refused']=0
    for i,(a,b) in enumerate([('','')]+seeds):
        if i:assert source.count(a)==1,a
        file.write_text((source.replace(a,b) if i else source)+'\n'+body)
        run(1,[laser,'build',file.name,'--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=131072','-o','cuts.wasm'],work,'build-cut.log',env)
        index=int(run(2,['node','cuts.js'],work,'run-cut.log',env))
        if not i:
            assert index==0
            two['wasm32']=len(unique)
            continue
        assert 0<index<=len(unique),(a,b,index)
        two['commands'][-1].update(seed=[a,b],failed_assertion=index)
        two['refused']+=1
    print('rotation',len(seen),'fixed',two['live'],'fresh',len(two['control_vectors']),'controls',len(unique),'distinct',two['refused'],'mutations refused',flush=True)
