"""Keep only the declarations reachable from the selected replay cases."""
import re
from check import test

def prune(code,tests,select):
    text=code+'\n'+tests
    declarations={}
    # The joined sources use unindented declaration headers. Retain the
    # whole body and contracts verbatim, omitting only export attributes.
    starts=list(re.finditer(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',text,re.M))
    for i,m in enumerate(starts):
        end=starts[i+1].start() if i+1<len(starts) else len(text)
        declarations[m[1]]=text[m.start():end].replace('@export_abi\n','')
    requested={name for name,body in declarations.items() if name.startswith('test_lc_') and select(name,body)}
    assert requested
    pending=list(requested)
    used=set()
    while pending:
        name=pending.pop()
        if name in used: continue
        used.add(name)
        pending.extend(set(re.findall(r'\b\w+\b',declarations[name])).intersection(declarations)-used)
    result='\n'.join(body for name,body in declarations.items() if name in used)
    return result,len(requested)

def relevant(module,name,body):
    keys={
        'admission':['test_lc_admission_'],
        'stream':['test_lc_stream_'],
        'flow':['test_lc_flow_'],
        'transfer':['test_lc_transfer_', 'lcc_check_rows_commit'],
        'browser':['lcc_check(s:', 'bad_json','lcc_check_reply'],
        'captures':['lcc_check(s:', 'lcc_sample', 'lcc_hash','captures_is_digest','capture_limits'],
        'parse':['lcc_check(s:', 'frame_tail'],
        'store':['lcc_pair','pair_limits','capture_limits'],
        'paths':['path_absolute','lcc_path','lcc_rotation','capture_limits'],
        'documents':['lcc_check_rows','capture_body','capture_drift'],
        'rows':['test_lc_rows_','lcc_check_rows','capture_body','capture_drift','capture_redact'],
        'operations':['browser_session','capture_files','lcc_check_temp'],
        'protocol':['lcc_check_request','lcc_check_reply','browser_styles'],
        'batches':['browser_batches','capture_drift','capture_body','capture_redact','lcc_pair'],
    }
    return any(word in body for word in keys[module])

def exercise(module,code,tests):
    source,count=prune(code,tests,lambda n,b: relevant(module,n,b))
    print(test(source,count))

def challenge(code,tests,faults):
    """Compile each single-fault call chain independently in one test unit.

    Replay the original witness and its mutant. Only callees upstream of
    the edit are renamed. The other functions are immutable shared code.
    """
    import json
    from check import run, OUT, LASER
    source=code+'\n'+tests
    starts=list(re.finditer(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',source,re.M))
    decl={m[1]:source[m.start():(starts[i+1].start() if i+1<len(starts) else len(source))].replace('@export_abi\n','')
          for i,m in enumerate(starts)}
    calls={k:set(re.findall(r'\b(\w+)\(',body)).intersection(decl)-{k} for k,body in decl.items()}
    witnesses=set()
    clones=[]
    records={}
    for i,(name,(witness,old,new)) in enumerate(faults.items()):
        root='test_lc_'+('captures_'+str(witness) if isinstance(witness,int) else witness)
        assert root in decl and old!=new
        witnesses.add(root)
        target=next(k for k in decl if k.startswith(('lcc_', 'lc_browser_', 'lc_captures_')) and old in decl[k])
        changed={target}
        for _ in range(len(decl)):
            next_set=changed|{k for k in calls if calls[k]&changed}
            if next_set==changed: break
            changed=next_set
        assert root in changed,(name,target,root)
        path={root}
        for _ in range(len(decl)):
            reachable=path|set.union(*(calls[k]&changed for k in path))
            if reachable==path: break
            path=reachable
        names={k:f'lcc_fault_{i}_{k}' for k in path}
        names[root]=f'test_lc_fault_{i}'
        for k in sorted(path):
            body=decl[k]
            if k==target: body=body.replace(old,new,1)
            clones.append(re.sub(r'\b(\w+)(?=\()',lambda m:names.get(m[1],m[1]),body))
        records[name]=dict(witness=root,variant=names[root],was=old,became=new)
    clean,n=prune(code,tests,lambda name,_:name in witnesses)
    path=OUT/'challenges.lsrk'
    path.write_text(clean+'\n'+'\n'.join(clones))
    result=json.loads(run(LASER,'test',path,'--native-timeout-ms','3600000','--json',failure=True))
    entry,=result['entries']
    assert entry['status']=='complete' and result['entry_errors']==0,entry['error']
    states={row['name']:row['status'] for row in entry['tests']}
    assert n==len(witnesses) and all(states[k]=='passed' for k in witnesses)
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    survivors=[name for name,r in records.items() if states[r['variant']]!='failed']
    assert not survivors,survivors
    for rec in records.values(): rec['failed']=1
    return records
