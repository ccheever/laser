from pathlib import Path
import os, subprocess

def sentences(site):
    # Keep the stock closure and the actual arguments of every said call.
    import re
    path=site/'session/src/origin_tests/closed.rs'
    body=path.read_text().split('fn each_way_an_edit_went_unsaved_has_its_sentence() {',1)[1].split('\n}',1)[0]
    closure=body.split('    let refused =',1)[0]
    cases=re.findall(r'\bsaid\(([\d_, ]+)\)',body)
    assert cases and body.count('said(')==len(cases)
    calls=['        let answers=said('+args+');\n        writeln!(output,"'+args.replace('_','').replace(' ','')+r'\t{}",serde_json::to_string(&answers).unwrap()).unwrap();' for args in cases]
    return closure+'\n'.join(calls)+r'''
        std::fs::write(std::env::var("SES_WAYS").unwrap(),output).unwrap();
'''

def vectors(work,phase):
    site=work/'tree'
    p=site/'session/src/origin.rs'
    original=p.read_text()
    vector=work/(phase+'.tsv')
    ways=work/(phase+'_ways.tsv')
    for path in (vector,ways):
        path.unlink(missing_ok=True)
    os.environ['SES_WAYS']=str(ways)
    os.environ['SES_VECTOR_PATH']=str(vector)
    cmd=['cargo','test','--offline','--locked','-p','exact-session','--lib','--','--exact','origin::ses_origin_oracle::vectors']
    try:
        body=Path('oracle/adapter/private.rs').read_text()
        at=body.rindex('    }\n}')
        body=body[:at]+'\n        let mut output=String::new();\n'+sentences(site)+'\n'+body[at:]
        p.write_text(original+'\n'+body)
        with (work/(phase+'_vectors.log')).open('w') as f:
            subprocess.run(cmd,cwd=site,stdout=f,stderr=subprocess.STDOUT,check=True)
        assert '1 passed' in (work/(phase+'_vectors.log')).read_text()
        assert ways.read_bytes()==Path('oracle/sentences.tsv').read_bytes()
        return vector.read_text()
    finally:
        p.write_text(original)

OBSERVER_CALLS=('ses_origin_read','ses_origin_observed','ses_origin_observe','ses_origin_ready','ses_origin_bind')

def observer(work,phase):
    site=work/'tree'
    tests=site/'session/tests'
    module=(tests/'origin_module.rs').read_text()
    source=module[module.index('const SOURCE:'):module.index('const PLAIN:')]
    helpers=module[module.index('fn shows('):module.index('#[test]')]
    p=tests/'ses_origin_observer.rs'
    result=work/(phase+'_observer.txt')
    cmd=['cargo','test','--offline','--locked','-p','exact-session','--test','ses_origin_observer']
    log=work/(phase+'_observer.log')
    result.unlink(missing_ok=True)
    try:
        p.write_text(Path('oracle/adapter/observer.rs').read_text()+'\n'+source+helpers)
        with log.open('w') as f:
            rc=subprocess.call(cmd,cwd=site,stdout=f,stderr=subprocess.STDOUT,env=dict(os.environ,SES_ORIGIN_OBSERVER=str(result)))
        if rc or '1 passed' not in log.read_text():
            return dict(command=' '.join(cmd),exit=rc,output=log.read_text()[-2200:].replace(str(work.parent.parent),'$SCRATCH'))
        row=dict(command=' '.join(cmd),exit=rc,observations=result.read_text().splitlines())
        if phase=='linked':
            row['bypass']={}
            for name in OBSERVER_CALLS:
                run=subprocess.run(cmd,cwd=site,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,
                    env=dict(os.environ,SES_ORIGIN_OBSERVER=str(result),SES_ORIGIN_DROP=name))
                rejected=run.returncode!=0 and 'omitted '+name in run.stdout and 'test registered_observer ... FAILED' in run.stdout
                row['bypass'][name]=dict(exit=run.returncode,refused=rejected)
                if not rejected: row['bypass'][name]['output']=run.stdout[-1000:]
        return row
    finally:
        p.unlink()
