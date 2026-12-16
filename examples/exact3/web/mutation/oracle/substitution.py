"""Experimental control build. The production bridge never includes these branches."""
from collections import Counter
import json, os, re, shutil, subprocess
from pathlib import Path
import call_audit, suites
from adapter import patch

def functions(text):
    items={}
    for name in re.findall(r'(?m)^(?:pub\(\w+\) )?fn (\w+)\(',text):
        start=text.index('{',text.index('fn '+name+'('))+1
        end=text.index('\n}',start)
        items[name]=text[start:end]
    return items

def controls(tree,reference):
    methods=[]
    for module in ['mutation_host','mutation_gates','mutation']:
        file=Path('web/src')/(module+'.rs')
        raw=(reference/file).read_text()
        current=(tree/file).read_text()
        stock=functions(raw)
        actual=functions(current)
        for name,original in stock.items():
            if actual[name]==original: continue
            methods.append(name)
            # The original script expects the one-argument sibling. The
            # bridge shares a converted writes array with its other calls.
            if name=='script':
                original=original.replace('host::mutation_sends(plan)?','host::original_sends(plan)?')
            branch=f'selected.as_deref()==Ok("{name}")'
            if name in ('resource_gate','keyed_gate'): branch+=' || selected.as_deref()==Ok("both_gates")'
            if name=='arithmetic': branch+=' || selected.as_deref()==Ok("guarded")'
            body=f'''    k::trace("method@{name}");
    let selected=std::env::var("MUTATION_ORIGINAL");
    if {branch} {{
        eprintln!("stock body {name}");
        return (|| {{ {original}
        }})();
    }}
'''+actual[name]
            current=patch.edit(current,name,body)
        if module=='mutation_host':
            current+='\npub(super) fn original_sends(plan:&Plan)->Checked<(bool,bool)> {'+stock['mutation_sends']+'\n}\n'
        (tree/file).write_text(current)
    assert len(set(methods))==len(methods)
    return sorted(methods)

def invoke(folder,tests,case,key,name):
    table=folder/'control.tsv'
    table.write_text('')
    target='lib' if case.startswith('mutation::') else 'collection' if case.startswith('emitter_') else 'saves'
    cmd=[str(tests[target]),'--exact',case,'--nocapture']
    env=dict(os.environ,MUTATION_CALLS=str(table),
        NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    env[key]=name
    result=subprocess.run(suites.offline(cmd),cwd=folder/'workspace/web',env=env,
        stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (folder/(key+'-'+name+'.log')).write_text(result.stdout)
    return result,call_audit.counts(table)

def examine(folder,methods):
    tests={}
    for label in ('templates','saves'):
        log=(folder/f'linked-{label}.log').read_text()
        for file,binary in re.findall(r'(?m)^     Running (.+?) \((.+)\)$',log):
            tests[Path(file).stem]=Path(binary)
    def returns(data):
        return Counter({k:n for k,n in data.items() if not k[1].startswith('method@')})
    all_calls=call_audit.counts(folder/'calls.tsv')
    data=returns(all_calls)
    expected=Counter()
    for row in call_audit.manifest.read_text().splitlines():
        case,op,n=row.split('\t')
        expected[case,op]=int(n)
    call_audit.verify(data,expected)
    costs=Counter()
    for (case,op),n in data.items(): costs[case]+=n
    restore={}
    missing=[]
    for name in methods:
        cases=sorted((c for c,op in all_calls if op=='method@'+name),key=lambda c:(costs[c],c))
        if not cases:
            missing.append(name)
            continue
        for case in cases:
            result,trial=invoke(folder,tests,case,'MUTATION_ORIGINAL',name)
            assert 'stock body '+name in result.stdout,(case,name,result.stdout[-400:])
            original=Counter({k:n for k,n in data.items() if k[0]==case})
            assert not result.returncode and '1 passed' in result.stdout,(case,name,result.stdout[-500:])
            try:call_audit.verify(returns(trial),original)
            except AssertionError:
                restore[name]=dict(case=case,missing={op:n for (_,op),n in (original-returns(trial)).items()})
                break
        assert name in restore,(name,cases)
    assert methods and not missing,missing
    # Repeat the audit's combined substitution on every observed gate case.
    # All assertions should still pass and every gate call should disappear.
    gates={}
    for (case,op),n in data.items():
        if op!='gate':continue
        result,trial=invoke(folder,tests,case,'MUTATION_ORIGINAL','both_gates')
        assert not result.returncode and '1 passed' in result.stdout and 'stock body ' in result.stdout,case
        original=Counter({k:v for k,v in data.items() if k[0]==case})
        assert original-returns(trial)==Counter({(case,op):n}) and not returns(trial)-original,case
        try:call_audit.verify(returns(trial),original)
        except AssertionError:gates[case]=n
        else:raise AssertionError(('accepted gate substitution',case))
    assert gates
    changed={}
    for name in sorted({op for _,op in data}):
        case=min((case for case,op in data if op==name),key=lambda c:(costs[c],c))
        result,trial=invoke(folder,tests,case,'MUTATION_AFTER',name)
        assert (case,name) in trial and 'discarded '+name in result.stdout
        assert result.returncode and '1 failed' in result.stdout,(case,name,result.stdout[-400:])
        changed[name]=case
    assert set(restore)==set(methods) and set(changed)=={op for _,op in expected}
    assert all(result['missing'] for result in restore.values())
    result=dict(both_gates=gates,registered=methods,unobserved=missing,stock_rejected=restore,post_call_rejected=changed,
        command='MUTATION_ORIGINAL=method or MUTATION_AFTER=entry linked_test --exact case --nocapture')
    (folder/'result.json').write_text(json.dumps(result,indent=2)+'\n')
    print('substitution',len(methods),len(restore),missing,len(changed),flush=True)
    return result

def check(work,run):
    folder=work/'replacement'
    folder.mkdir(exist_ok=True)
    for f in ['libwebmutation.a','webmutation.rs']:shutil.copy(work/f,folder/f)
    # Inject the second fault after the foreign call and its normal status
    # check. Even a wrapper which calls K for the trace must use its result.
    path=folder/'webmutation.rs'
    def discard(m):
        name=m[2]
        return m[1]+f'''
    if std::env::var("MUTATION_AFTER").as_deref()==Ok("{name}") {{
        eprintln!("discarded {name}");
        return Err(LaserError::ContractViolation);
    }}'''
    text,n=re.subn(r'(?m)^(    let st = unsafe \{ laser_web_mutation_(\w+)\(.*\n    LaserError::from_status\(st\)\?;)',discard,path.read_text())
    assert n==len(Path('oracle/abi.txt').read_text().splitlines()),n
    path.write_text(text)
    previous=os.environ['TMPDIR']
    os.environ['TMPDIR']=str(folder)
    try:
        tree=patch.prepare(folder,False,run)
        methods=controls(tree,Path(os.environ['RUST_TREE']))
        (folder/'methods.json').write_text(json.dumps(methods))
        results=suites.suites(folder,False,run,prepared=True)
        assert len(results)==2 and all(r['passed'] and not r['exit'] for r in results.values())
        return examine(folder,methods)
    finally:
        os.environ['TMPDIR']=previous

if __name__=='__main__':
    import check as driver
    check(driver.work,driver.run)
