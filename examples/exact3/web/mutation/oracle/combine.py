"""Use the web lead's exact production join, preserving the shared files."""
import os,sys,subprocess,tempfile,json,re,test_report
from pathlib import Path

def check(work):
    here=Path.cwd()
    os.chdir(here.parent)
    sys.path.insert(0,str(Path('oracle').resolve()))
    try:
        import join
        results=[]
        for optional in [[],['modules']]:
            groups=['sanitize','edits','lower','expressions','events','controls','hooks','shapes','active','resources','sources']+optional+['mutation']
            with tempfile.TemporaryDirectory(dir=work) as temp:
                path=join.assemble(groups,Path(temp),{})
                proc=subprocess.run([os.environ['LASER'],'check',path],capture_output=True,text=True)
                output=(proc.stdout+proc.stderr).replace(temp,'$TMPDIR')
                results.append(dict(groups=groups,command='$LASER check $TMPDIR/webjoined.lsrk',
                                    exit=proc.returncode,output=output[:1000]))
                if not optional or proc.returncode: continue
                log=results[-1]
                for target in ['native64','wasm32']:
                    args=['--static-lib',Path(temp)/'libwebjoined.a','--emit-abi',temp] if target=='native64' else ['--target=wasm32','-o',Path(temp)/'webjoined.wasm']
                    cmd=[os.environ['LASER'],'build',path,'--release','--lean',*args]
                    output=subprocess.check_output(cmd,text=True)
                    a,t=map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)',output,re.M).groups())
                    log[target]=dict(approved=a,residual=t-a,command=' '.join(map(str,cmd)).replace(temp,'$TMPDIR').replace(os.environ['LASER'],'$LASER'))
                    print(target,log[target],flush=True)
                tests=Path(temp)/'joincases.lsrk'
                tests.write_text(path.read_text()+'\n'+(here/'oracle/joined.lsrk').read_text().replace('\t','  '))
                data=json.loads(subprocess.check_output([os.environ['LASER'],'test',tests,'--json','--native-timeout-ms','3600000']))
                test_report.complete(data,tests)
                expected=set(re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',tests.read_text()))
                assert {'test_web_mutation_join_gate_order','test_web_mutation_join_frame'}<=expected
                seen={t['name'] for t in data['entries'][0]['tests']}
                assert data['passed']==len(expected) and seen==expected,(expected-seen,seen-expected)
                log['test']=json.loads(json.dumps(data).replace(temp,'$TMPDIR'))
                log['test_command']='$LASER test $TMPDIR/joincases.lsrk --json --native-timeout-ms 3600000'
        return results
    finally:
        sys.path.pop(0)
        os.chdir(here)

if __name__=='__main__': print(check(Path(os.environ['TMPDIR'])))
