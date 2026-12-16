"""Run the actual workspace suites in a private mirror, preserving both failures and passes."""
import hashlib,json,os,sys,shutil,subprocess,re,shlex
from pathlib import Path
from adapter.install import install,adapter
import cases as roster, turn_cases

command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']

def setup(base,rust):
    tree=base/'tree'
    if tree.exists():
        if not (tree/'.vocab-scratch').is_file():raise RuntimeError('unmarked existing tree')
        if (tree/'target').exists():(tree/'target').rename(base/'previous-target')
        shutil.rmtree(tree)
    shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,files:['.git','target'] if Path(p)==rust else [])
    subprocess.run(['git','init','-q'],cwd=tree,check=True)
    subprocess.run(['git','add','-f','--','.',':!target'],cwd=tree,check=True)
    (tree/'.vocab-scratch').touch()
    if (base/'previous-target').exists():(base/'previous-target').rename(tree/'target')
    for name in ['functions.rs','vocab.rs','vocab/card.rs','vocab/concepts.rs']:
        (tree/'contract/cli/src'/name).touch()

def run(base,work,rust,phase):
    tree=base/'tree'
    assert (tree/'.vocab-scratch').is_file()
    temp=base/'fixtures'
    temp.mkdir(exist_ok=True)
    env=dict(os.environ,TMPDIR=str(temp),CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(tree/'target'))
    env.pop('EXACT_ROOT',None)
    if phase=='adapter':
        install(tree,rust,work)
        env.update(VOCAB_WORK=str(work),RUSTC_WRAPPER=str(adapter/'compiler.py'),RUSTDOCFLAGS='-L dependency='+str(work)+' --extern vocab_turn='+str(work/'libvocab_turn.rlib')+' --extern vocab_k='+str(work/'libvocab_k.rlib'))
    path=base/(phase+'-full.log')
    with path.open('w') as log:
        status=subprocess.run(command,cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
    (base/(phase+'.exit')).write_text(str(status))
    supplement(base,tree,phase,env)
    if phase=="adapter":turn_cases.additional(base,tree,rust,env)

def supplement(base,tree,phase,env):
    log=(base/(phase+'-full.log')).read_text(errors='replace')
    match=re.search(r'Running tests/it/main.rs \((.+?)\)',log)
    if not match:raise RuntimeError(log[-1800:])
    binary=tree/match[1]
    cli=tree/'contract/cli'
    def invoke(args,tag):
        row=subprocess.run([binary,*args],cwd=cli,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (base/(phase+'-'+tag+'.log')).write_bytes(row.stdout)
        return row.stdout.decode(errors='replace')
    names=set(re.findall(r'^(.*): test$',invoke(['--list'],'list'),re.M))
    # Capture every actual argv without changing any test assertion.
    capture=base/(phase+'-args')
    if capture.exists():shutil.rmtree(capture)
    capture.mkdir()
    env['VOCAB_INPUTS']=str(capture)
    shim=base/'capture'
    subprocess.run(['rustc','--edition=2021',adapter.parent/'capture.rs','-o',shim],env=env,check=True)
    target=tree/'target/debug/contract'
    real=target.with_name('contract-stock')
    target.rename(real)
    try:
        shutil.copyfile(shim,target)
        target.chmod(0o755)
        selected=invoke(['vocab::','docs::','--test-threads=2'],'selected')
        roster.capture(base,phase,binary,cli,env,results(selected))
    finally:real.replace(target)
    args=sorted(p.read_bytes().decode().split('\0')[:-1] for p in capture.iterdir())
    (base/(phase+'-inputs.json')).write_text(json.dumps(args))
    if args!=roster.expected(names):
        print('Capture changed, inspect both multisets',flush=True)
    # A stack overflow aborts a test binary. Keep the failure, then run
    # the remaining cases. Bisect aborts down to individual names.
    section=log[match.end():].split('     Running ',1)[0]
    rest=sorted(names-set(results(section))-set(results(selected)))
    def retry(batch,tag):
        if not batch:return
        text=invoke(['--test-threads=2','--exact',*batch],tag)
        missing=sorted(set(batch)-set(results(text)))
        if missing and len(batch)>1:
            at=(len(missing)+1)//2
            retry(missing[:at],tag+'a')
            retry(missing[at:],tag+'b')
    retry(rest,'tail')

def results(text):
    return dict(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',text,re.M))

if __name__=='__main__':
    base=Path(sys.argv[1]).resolve()
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vocabulary'
    rust=Path(os.environ['RUST_TREE']).resolve()
    if sys.argv[2]=='setup':setup(base,rust)
    else:run(base,work,rust,sys.argv[2])

def summary(base,phase,root):
    def read(suffix):
        return (base/(phase+'-'+suffix+'.log')).read_text(errors='replace')
    log=read('full')
    parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',log,maxsplit=1,flags=re.M)
    assert len(parts)==2
    def count(s):
        seen=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',s,re.M)
        return {k:sum(t==k for _,t in seen) for k in ('ok','FAILED','ignored')}
    selected=read('selected')
    names=set(re.findall(r'^(.*): test$',read('list'),re.M))
    section=log.split('Running tests/it/main.rs (')[1].split('     Running ',1)[0]
    it=results(section)
    it.update(results(selected))
    for path in sorted(base.glob(phase+'-tail*.log')):
        it.update(results(path.read_text(errors='replace')))
    # Use target-qualified names. Keep both the original failure and
    # the recovered cases when an integration binary aborts.
    outcome={}
    pieces=re.split(r'^ +Running (.+?) \(.+?\)\s*$',log,flags=re.M)
    for target,body in zip(pieces[1::2],pieces[2::2]):
        if target=='tests/it/main.rs':continue
        for name,status in results(body).items():
            outcome[target+'::'+name]=status
    for name in names:outcome['tests/it/main.rs::'+name]=it.get(name,'uncompleted')
    unit={k:v for k,v in results(log).items() if k.startswith(('functions::tests::','vocab::card::tests::'))}
    argv=json.loads((base/(phase+'-inputs.json')).read_text())
    failures=sorted(n for n,s in it.items() if s=='FAILED')
    missing=sorted(names-it.keys())
    failed_other=sorted(k for k,v in results(log).items() if v=='FAILED' and k not in it)
    cases=results(selected)
    assigned={k for k in names if k.startswith(('vocab::','docs::'))}
    assert cases.keys()==assigned,assigned-cases.keys()
    row=dict(phase=phase,command=shlex.join(command),contract_observed=count(parts[0]),dependent=count(parts[1]),
        failed_targets=re.findall(r'^    `(-p [^`]+)`',log,re.M),stack_overflow='fatal runtime error: stack overflow' in log,
        test_inventory=hashlib.sha256(json.dumps(sorted(outcome)).encode()).hexdigest(),
        qualified_failures=sorted(n for n,v in outcome.items() if v=='FAILED'),
        ignored=sorted(n for n,v in outcome.items() if v=='ignored'),
        integration_binary=len(names),it_results={k:sum(v==k for v in it.values()) for k in ('ok','FAILED','ignored')},
        uncompleted=missing,it_failures=failures,other_failures=failed_other,unit=unit,
        selected_command='it vocab:: docs:: --test-threads=2',selected=count(selected),selected_failures=sorted(n for n,v in cases.items() if v=='FAILED'),
        supplemental_command='it --test-threads=2 --exact <remaining names, bisected on abort>',supplemental_runs=len(list(base.glob(phase+'-tail*.log'))),
        case_inputs=roster.summarize(base,phase,cases),
        captured=len(argv),same_inputs=argv==roster.expected(names))
    status=base/(phase+'.exit')
    if status.exists():row['exit']=int(status.read_text())
    else:row['exit']='nonzero (numeric status not retained)'
    def clean(text):
        text=text.replace(str(base),'$SCRATCH')
        return re.sub(r'/Users/[^/]+/', '$HOME/',text)
    excerpts=[x for x in log.splitlines() if 'fatal runtime error:' in x or x.startswith('error: test failed')]
    excerpts += [line[:400] for line in selected.splitlines() if line.startswith(('thread ', 'assertion ', 'assertion failed', 'test result:','---- '))]
    row['output']=clean('\n'.join(excerpts))
    return row

def collect(base,root,report):
    stock,port=[summary(base,x,root) for x in ['stock','adapter']]
    report['rungs']['3']=[stock,port]
    report['compiler_calls']=turn_cases.collect(base,port['case_inputs'])
    report['same_case_inputs']=stock['case_inputs']==port['case_inputs']
    def failed(a):return set(a['qualified_failures']+a['uncompleted'])
    report['integration_delta']=dict(adapter_only=sorted(failed(port)-failed(stock)),stock_only=sorted(failed(stock)-failed(port)))
    report['rung3_passed']=all(x['exit']==0 and not failed(x) and x['same_inputs'] and x['dependent']['ok']>0 for x in (stock,port))
    report['stock_control_matched']=report['same_case_inputs'] and comparable(stock,port)
    return report['stock_control_matched']

def comparable(stock,port):
    # A matched red control is enough for regression testing only.
    # Rung 3 still requires both full Cargo runs to pass.
    for field in ('test_inventory','qualified_failures','ignored','uncompleted','stack_overflow',
                  'it_failures','other_failures','unit','selected','dependent','exit'):
        if stock[field]!=port[field]:return False
    if sorted(stock['failed_targets'])!=sorted(port['failed_targets']):return False
    for row in [stock,port]:
        if row['exit'] not in (0,101) or not row['same_inputs'] or not row['dependent']['ok']:return False
        if row['exit']!=0 and not (row['qualified_failures'] or row['uncompleted']):return False
        if not row['unit'] or any(v!='ok' for v in row['unit'].values()):return False
    return True
