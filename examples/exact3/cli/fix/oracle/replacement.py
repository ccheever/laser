import json
from replay import lit

def traces(oracle):
    out=[(oracle/'trace.lsrk').read_text()]
    cases=json.loads((oracle/'files.json').read_text())
    for i,(name,mode,taken,finish,before,now,content,status,detail,sibling,after,kept) in enumerate(cases):
        assert mode==kept
        steps=[1,2,3,4,5]+([6] if content else [])+[7,8,9,10]
        if status==3: steps=[]
        elif sibling: steps.append(11)
        if status in (1,2):steps.append(12)
        steps.append(0)
        out.append(f"""pub fn test_xcli_replace_{i}() -> bool:
	facets fuel
	return xcli_f_trace(name: {lit(bytes(name))}, mode: {mode}, taken: {taken}, finish: {finish}, before: {lit(before.encode())}, now: {lit(bytes(now))}, bytes: {lit(bytes(content))}, status: {status}, detail: {lit(detail.encode())}, sibling: {lit(sibling.encode())}, after: {lit(bytes(after))}, steps: {lit(bytes(steps))})""")
    for point in [1,2,3,4,5,6,7,8,10,11,13,14]:
        steps=list(range(1,point+1))
        status=1
        if point in (3,14):
            status=0
            steps=list(range(1,12))
            if point==14:steps[5:5]=[6,6]
        elif point==13:
            steps=[1,2,3,4,5,6,9,12]
            status=4
        elif point>1:
            if 6<=point<=8:steps.append(9)
            steps.append(12)
        out.append(f"""pub fn test_xcli_failure_{point}() -> bool:
	facets fuel
	return xcli_f_inject(point: {point}, steps: {lit(bytes(steps+[0]))}, status: {status})""")
    return '\n'.join(out)+'\n'

def check_files(run,oracle,w,source):
    """Compare real directories and run the untouched replacement test module."""
    from pathlib import Path
    import os,shutil,sys
    shutil.copy(source/'replace.rs',w/'stock.rs')
    shutil.copy(source/'replace_tests.rs',w)
    shutil.copy(oracle/'adapter/replace.rs',w/'host.rs')
    shutil.copy(oracle/'files.rs',w)
    for name,flags in [('stockfiles',[]),('kfiles',['--cfg','typed','-L','.','-lstatic=manual'])]:
        run.link(w/'files.rs',name,*flags)
        text=run.run(w/name)
        assert text.encode()==(oracle/'files.json').read_bytes(),name
        run.report[name]=len(json.loads(text))
    # Rust's test harness needs unwind support. The pinned release
    # profile uses abort, so take the test dependencies from dev.
    os.environ['CARGO_PROFILE_DEV_DEBUG']='0'
    raw=run.run('cargo','build','--offline','--locked','-p','exact-diag',
                '--lib','--message-format=json',cwd=run.tree)
    args=['--edition=2021','-O']
    for artifact in map(json.loads,raw.splitlines()):
        if artifact['reason']!='compiler-artifact':continue
        for name in artifact['filenames']:
            if name.endswith(('.rlib','.dylib','.so')):
                args.extend(['-L',str(Path(name).parent)])
                if artifact['target']['name']=='exact_diag':
                    args.extend(['--extern','exact_diag='+name])
    (w/'devflags').write_text('\n'.join(args)+'\n')
    original=(w/'stock.rs').read_text()
    tests=original[original.index('#[cfg(test)]'):]
    module='mod bridge {pub mod library {include!(env!("XCLI_BINDINGS"));}}\n'
    (w/'host_tests.rs').write_text(module+(w/'host.rs').read_text()+'\n'+tests)
    outcomes={}
    for name,flags in [('stock',[]),('host_tests',['-L','.','-lstatic=manual'])]:
        run.run('rustc','--test',name+'.rs','@devflags',*flags,'-o',name)
        text=run.run(w/name,'--test-threads=1')
        outcomes[name]=sorted(line for line in text.splitlines() if line.startswith('test tests::'))
        assert len(outcomes[name])==(6 if sys.platform=='darwin' else 5)
        assert all(line.endswith(' ... ok') for line in outcomes[name])
    assert outcomes['stock']==outcomes['host_tests']
    run.report['replacement_tests']=outcomes
    print('Compared',run.report['kfiles'],'file cases and',len(outcomes['stock']),'original tests',flush=True)

def mutations(run,body,tests):
    import re
    from pathlib import Path
    source=Path('fix/replace.lsrk').read_text().rstrip()
    assert body.count(source)==1
    seeds=[
        ('sibling','b".exact-fix."','b".exact-fix-"','replace_0'),
        ('exhaustion','attempt==1000','attempt==999','replace_17'),
        ('mode','as_u64(mode)|128','as_u64(mode)|64','replace_0'),
        ('zero write','if count==0:', 'if count==1:','failure_13'),
        ('short write','if written<length:', 'if written>length:','failure_14'),
        ('retry','prior==6 and reply==2','prior==6 and reply==1','failure_14'),
        ('sync','if written==length: op=7','if written==length: op=8','replace_14'),
        ('stale','not dst.eq_at(0,before)','dst.eq_at(0,before)','replace_12'),
        ('first error','state[5]=prior','state[5]=0','failure_7'),
        ('cleanup','if prior==12: op=0','if prior==12: op=1','failure_11'),
    ]
    split=re.split(r'(?=pub fn test_xcli_)',tests)
    labels=[]
    for label,before,after,case in seeds:
        assert source.count(before)==1,before
        fault=body.replace(source,source.replace(before,after))
        test=next(t for t in split if t.startswith('pub fn test_xcli_'+case+'('))
        assert run.replay(fault,split[0]+test,True)['failed']==1
        labels.append(label)
        print('Refused',label,flush=True)
    return labels
