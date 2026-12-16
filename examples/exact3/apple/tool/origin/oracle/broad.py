"""Run the two broad suites with the same exclusions on both arms."""
from pathlib import Path
import json, os, re, subprocess
def broad(root,env,work,tree,linked_only=False):
    folder=work/'providers'
    previous=json.loads((root/"broad.json").read_text()) if linked_only else []
    out=[]
    for title,package,suite,flags in [
        ('library','exact-apple-tool','--lib',['--skip','tests::terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
        ('table','exact-cli','--test table',[]),
    ]:
        for mode in ('stock','linked'):
            label=title+'-'+mode
            if linked_only and mode=='stock':
                out.append(next(s for s in previous if s['label']==label))
                continue
            settings=env.copy()
            # Hostless CLI fixtures create Unix sockets under TMPDIR.
            # Keep the suite below the Darwin sockaddr_un length bound.
            if title=='table':
                host=subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].splitlines()[0]
                tmp=os.path.relpath(env['CARGO_TARGET_DIR'],tree/'cli')
                runner='CARGO_TARGET_'+host.upper().replace('-','_')+'_RUNNER'
                settings[runner]='/usr/bin/env TMPDIR='+tmp
            trace=folder/(label+'.trace')
            trace.unlink(missing_ok=True)
            args=['cargo','test','--offline','--locked']
            if mode=='linked':
                args+=['--config','profile.test.package.exact-apple-tool.codegen-units=251']
                settings.update(ORIGIN_LINK='1',ORIGIN_WORK=str(folder),ORIGIN_TRACE=str(trace),
                                RUSTC_WRAPPER=str(root/'oracle/driver.py'))
            args+=['-p',package,*suite.split(),'--','--test-threads=1',*flags]
            print(' '.join(args),flush=True)
            log=folder/(label+'.log')
            with log.open('w') as f:
                status=subprocess.call(args,cwd=tree,env=settings,stdout=f,stderr=subprocess.STDOUT)
            text=log.read_text()
            matches=re.findall(r'test result: \w+. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',text)
            results=dict(label=label,command=' '.join(args),exit=status,
                         failures=re.findall(r'^test (.+?) \.\.\. FAILED$',text,re.M),
                         calls=len(trace.read_text().splitlines()) if trace.exists() else 0)
            if title=='table': results['runner']='/usr/bin/env TMPDIR=<relative path from cli to $TARGET>'
            if matches: results.update(dict(zip(('passed','failed','ignored','measured','filtered'),map(int,matches[-1]))))
            if status:
                excerpt=text.split('\nfailures:\n',1)[-1][-5000:]
                results['output']=excerpt.replace(str(work),'$WORK').replace(str(tree),'$TREE').replace(env['CARGO_TARGET_DIR'],'$TARGET')
            print(results,flush=True)
            out.append(results)
            (root/'broad.json').write_text(json.dumps(out,indent=2)+'\n')
    return out

def verify(out,work):
    assert [s['label'] for s in out]==['library-stock','library-linked','table-stock','table-linked']
    for suite in out:
        label=suite['label']
        prefix=work/'providers'/label
        text=prefix.with_suffix('.log').read_text()
        counts=re.findall(r'test result: \w+. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',text)
        assert counts and list(map(int,counts[-1]))==[suite[k] for k in ('passed','failed','ignored','measured','filtered')]
        assert bool(suite['failed'])==bool(suite['exit'])
        if label.endswith('-linked'):
            assert suite['calls']==len(prefix.with_suffix('.trace').read_text().splitlines())>0
        assert suite['failures']==re.findall(r'^test (.+?) \.\.\. FAILED$',text,re.M)
    for stock,linked in zip(out[::2],out[1::2]):
        assert 'passed' in stock and 'passed' in linked and linked['calls']
        assert stock['failures']==linked['failures']
        assert stock['failed']==len(stock['failures'])
        for key in ('passed','failed','ignored','filtered','exit'):
            assert stock[key]==linked[key]
    return out
if __name__=='__main__':
    work=Path(os.environ['ORIGIN_WORK'])
    verify(broad(Path.cwd(),dict(os.environ),work,Path(os.environ['RUST_TREE'])),work)
