"""Replay linked failures in a private, unmodified copy of the workspace."""
import os,re,shutil,subprocess
from pathlib import Path
from status import failures,totals

def controls(root,work,report,clean):
    tree=work/'stock'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    (tree/'target').mkdir(exist_ok=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'stock-build'),EXACT_ROOT_PUBLICATIONS=str(tree/'web/tests/control-differential/published-release.json'),
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    results=report['controls']={}
    for label,package in [('dependent','exact-web-routes-check'),('web','exact-static-web'),
                          ('assigned','exact-static-web'),('dialogs','exact-static-web')]:
        text=(work/(label+'.log')).read_text()
        cases=failures(text)
        if not cases: continue
        targets=sorted(set(re.findall(r'-p '+package+r' (--lib|--test [\w-]+)'+chr(96),text)))
        assert targets
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
        cmd+=[word for target in targets for word in target.split()]
        cmd+=['--','--exact']
        if label in ('assigned','dialogs'):cmd+=['--include-ignored']
        cmd+=sorted(cases)
        print('stock',label,len(cases),'cases',flush=True)
        log=work/('stock-'+label+'.log')
        with log.open('w') as stream:
            code=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT).returncode
        original=log.read_text()
        seen=failures(original)
        def sites(s):return dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+):$",s))
        a,b=sites(text),sites(original)
        path=Path('oracle/failures')/log.with_suffix('.txt').name
        path.write_text(clean(original).strip()+'\n')
        results[label]=dict(totals(original),exit=code,output=str(path),command=' '.join(cmd),
            only_linked=sorted(cases-seen),only_stock=sorted(seen-cases),
            site_difference=sorted(c for c in cases if not a.get(c) or a.get(c)!=b.get(c)))
        print(label,sorted(cases^seen),flush=True)
