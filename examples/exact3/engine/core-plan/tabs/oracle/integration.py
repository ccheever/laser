from pathlib import Path
import collections, hashlib, os, re, subprocess, shutil
import overlay

def run_tests(mode, rust, work):
    env = dict(os.environ, CARGO_PROFILE_TEST_DEBUG='0')
    tree = rust
    if mode=='adapter':
        tree=overlay.prepare(rust,work,mode)
        (work/'linked').mkdir(exist_ok=True)
        for name in ['tabs.rs','libtabs.a']:
            dest=work/'linked'/name
            src=work/'abi'/name
            if not dest.exists() or dest.read_bytes()!=src.read_bytes(): shutil.copyfile(src,dest)
        env.update(CARGO_TARGET_DIR=str(work/'adapter-target'),CP_TABS_ABI=str(work/'linked'))
    output=work/(mode+'.tsv')
    output.unlink(missing_ok=True)
    env.update(EXACT_CORE_PLAN_CENSUS_OUTPUT=str(output))
    cmd='cargo test --offline --locked --no-fail-fast -p exact-core-plan -p exact-engine-origin -- --test-threads=2'
    log=work/(mode+'.log')
    with log.open('w') as file:
        result=subprocess.run(cmd.split(),env=env,cwd=tree,stdout=file,stderr=subprocess.STDOUT)
    row=dict(command=cmd, mode=mode, exit=result.returncode)
    jobs=[]
    package=''
    suite=''
    for line in log.read_text().splitlines():
        if line.strip().startswith('Running '):
            suite=line.strip().split(' (')[0]
            package=re.search(r'exact-(core-plan|engine-origin)',line)[0]
        if line.strip().startswith('Doc-tests '):
            package=line.split()[-1].replace('_','-')
            suite='docs'
        m=re.match(r'test (.*?) \.\.\. (ok|FAILED|ignored)\b',line)
        if m: jobs.append((package,suite,m[1],m[2]))
    for pkg in ['exact-core-plan','exact-engine-origin']:
        row[pkg]=dict(collections.Counter(status for p,_,_,status in jobs if pkg==p))
    row['tabs_passed']=sum(status=='ok' and case.startswith('tabs::tests::') for _,_,case,status in jobs)
    if output.exists(): row['census_sha256']=hashlib.sha256(output.read_bytes()).hexdigest()
    if result.returncode:
        row['failures']=[case for _,_,case,status in jobs if status=='FAILED']
        row['errors']=[s for s in log.read_text().splitlines() if 'census differs' in s or s.startswith('error')][:10]
    print(row,flush=True)
    return row, sorted(jobs)

def integration(rust,work,log):
    adapter,b=run_tests('adapter',rust,work)
    log.append(adapter)
    stock,a=run_tests('stock',rust,work)
    log.append(stock)
    match=bool(a) and a==b and 'census_sha256' in stock and stock['census_sha256']==adapter.get('census_sha256')
    log.append(dict(command='compare test outcomes and census bytes', exit=int(not match), tests=len(a)))
    if not match or stock['exit'] or adapter['exit']: raise SystemExit(1)
