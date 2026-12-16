"""Run the entire non-ignored suite in indexed copies. Never write through fixture links."""
import json,os,re,shutil,subprocess
from pathlib import Path
from integrate import install

def full(tree,work,lib,cargo):
    reports={}
    for name in ('stock','adapter'):
        dest=work/('full-'+name)
        if dest.exists(): shutil.rmtree(dest)
        shutil.copytree(tree,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        extra=install(dest,lib) if name=='adapter' else dict(CARGO_TARGET_DIR=str(work/'stock-build'))
        for args in [['init','-q','-b','main'],['add','-f','.'],['-c','user.name=Fixture','-c','user.email=fixture@example.invalid','commit','-qm','fixture']]:
            subprocess.run(['git',*args],cwd=dest,check=True)
        cmd=cargo+['--no-fail-fast','--','--test-threads=1']
        logfile=work/('full-'+name+'.log')
        with logfile.open('w') as f:
            p=subprocess.run(cmd,cwd=dest,env=dict(os.environ,**extra),text=True,stdout=f,stderr=subprocess.STDOUT)
        log=logfile.read_text(errors='replace')
        cases=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',log,re.M)
        failed=sorted(n for n,r in cases if r=='FAILED')
        if not cases or (p.returncode and not failed): raise RuntimeError(log[-1800:])
        reports[name]=dict(command=' '.join(cmd),exit=p.returncode,passed=sum(r=='ok' for _,r in cases),
            ignored=sum(r=='ignored' for _,r in cases),failures=failed)
        print(name,reports[name],flush=True)
        failures='\n'.join(re.findall(r'^---- .*? stdout ----.*?(?=^---- |^failures:)',log,re.M|re.S))
        Path('oracle/'+name+'-failures.log').write_text(failures.replace(str(work),'$WORK'))
    Path('oracle/full.json').write_text(json.dumps(reports,indent=2)+'\n')
    return reports

if __name__=='__main__':
    from check import tree,work,cargo
    full(tree,work,work/'build',cargo)
