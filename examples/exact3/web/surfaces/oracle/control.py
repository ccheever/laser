"""On integrated failures rerun the same tests against an unmodified copy."""
import os, re, shutil, subprocess as sp
from pathlib import Path as P

def diagnostic(d,tree,results):
    control={}
    root=d/'control'
    for package,result in results.items():
        if not result['code']: continue
        log=(d/(package+'.log')).read_text()
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        targets=re.findall(r'error: test failed, to rerun pass .-p '+package+r' (--lib|--test [^\s`]+)',log)
        def clean(text):
            return text.replace(str(d),'<scratch>').replace(str(tree),'<reference>')
        result['errors']=clean(result['errors'])
        result['first_diagnostics']=[]
        for name in failed:
            block=log.partition('---- '+name+' stdout ----')[2].split('----',1)[0]
            lines=block.partition('panicked at ')[2].splitlines()
            result['first_diagnostics'].append([name,clean(' '.join(lines[:3])[:360])])
        if not failed: continue
        if not root.exists():
            shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
        for target in dict.fromkeys(targets): cmd+=target.split()
        cmd+=['--','--exact',*failed]
        path=d/(package+'-control.log')
        with path.open('w') as f:
            env=dict(os.environ,RUST_TEST_THREADS='2',CARGO_TARGET_DIR=str(P(os.environ['CARGO_TARGET_DIR'])/'surfaces-control'))
            proc=sp.run(cmd,cwd=root,env=env,stdout=f,stderr=sp.STDOUT)
        errors=re.findall(r'^test (\S+) \.\.\. FAILED$',path.read_text(),re.M)
        control[package]=dict(command=' '.join(cmd),code=proc.returncode,selected=len(failed),failed=len(errors),failed_tests=errors,unmatched=sorted(set(failed)-set(errors)))
    return control

def compare_locations(d,results):
    # Match independent assertions, even when thread IDs and the temporary
    # paths in Bun output change. Leave a missing panic location unknown.
    def locations(text):
        return dict(re.findall(r"^thread '([^']+)'[^\n]* panicked at ([^\n]+)",text,re.M))
    for package,row in results.items():
        adapted=locations((d/(package+'.log')).read_text())
        original=locations((d/(package+'-control.log')).read_text())
        row['same_panic_location']=sum(name in original and original[name]==location for name,location in adapted.items())
        row['different_panic_locations']={name:[location,original.get(name)] for name,location in adapted.items() if location!=original.get(name)}

        def messages(path):
            # Exclude the optional backtrace hint and the test runner's footer.
            raw=path.read_text()
            raw=re.sub(re.escape(str(d))+r'/(workspace|control)/','<tree>/',raw)
            raw=re.sub(re.escape(str(d))+r'/\.tmp\w+/','<temp>/',raw)
            panics=re.findall(r"^thread '([^']+)'[^\n]* panicked at (.*?)(?=\n---- \S+ stdout ----|\nfailures:|\Z)",raw,re.M|re.S)
            return {name:msg.partition('\nnote: run with `RUST_BACKTRACE=1`')[0].strip() for name,msg in panics}

        left=messages(d/(package+'.log'))
        right=messages(d/(package+'-control.log'))
        row['same_normalized_panic']=sum(bool(msg) and msg==right.get(name) for name,msg in left.items())
        row['different_normalized_panics']=sorted(k for k in left.keys() & right.keys() if left[k]!=right[k])

def compare_failures(results,controls):
    """Accept only completed suites with no failure absent from stock Rust."""
    for package,result in results.items():
        if not result['passed'] or not result['suites']:
            return False
        failed=result['failed_tests']
        if len(failed)!=result['failed']:
            return False
        if not failed:
            if result['code']!=0:
                return False
            continue
        if result['code']!=101 or package not in controls:
            return False
        row=controls[package]
        if row['code']!=101 or row['selected']!=len(failed):
            return False
        if sorted(failed)!=sorted(row['failed_tests']):
            return False
        if row['different_panic_locations']:
            return False
    return bool(results)
