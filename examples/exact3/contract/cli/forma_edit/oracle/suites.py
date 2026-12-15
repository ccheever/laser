from stage import *
import re, json
cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
def environment():
    temp=work.parent.parent/'forma-fixtures'
    temp.mkdir(exist_ok=True)
    return dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(temp),FE_LIB=str(work),RUST_MIN_STACK='16777216',CARGO_PROFILE_TEST_DEBUG='0')
def summary(data):
    tests=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',data,re.M)
    failed=sorted(name for name,status in tests if status=='FAILED')
    targets=re.findall(r'^error: test failed, to rerun pass `(.*?)`',data,re.M)
    messages=[line.replace(str(tree),'$TREE')[:420] for line in data.splitlines() if 'overflowed its stack' in line or 'fatal runtime error' in line or 'instructions exceed' in line or 'format_slate failed' in line]
    return dict(passed=sum(status=='ok' for _,status in tests),failed=len(failed),ignored=sum(status=='ignored' for _,status in tests),failures=failed,failed_targets=targets,output=messages)
def execute(label,args=cmd):
    print('suite',label,flush=True)
    p=work/(label+'.log')
    with p.open('w') as f: r=subprocess.run(args,cwd=tree,env=environment(),stdout=f,stderr=subprocess.STDOUT)
    data=p.read_text(errors='replace')
    report=summary(data)
    report.update(command=' '.join(args),exit=r.returncode)
    if r.returncode and not report['failed_targets']:report['output'].append(data[-1400:].replace(str(work),'$WORK'))
    print(label,r.returncode,report['passed'],report['failed'],report['failed_targets'],flush=True)
    return report
if __name__=='__main__':
    import install
    install.install()
    print(execute('adapt_forms',['cargo','test','--offline','--locked','-p','contract','--test','it','--','forma_','--test-threads=2']))
    execute('adapted')
