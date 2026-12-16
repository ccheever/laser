"""Observe the exact libtest subprocesses whose output their parent captures."""
import os, re, subprocess

def children(work):
    closed=work/'tree/session/src/origin_tests/closed.rs'
    env=dict(re.findall(r'const (\w+): &str = "(EXACT_TEST_CLOSE_\w+)";',closed.read_text()))
    rows={}
    for module in ('','dropped','store_close'):
        path=closed if not module else closed.with_suffix('')/(module+'.rs')
        for body in path.read_text().split('#[test]')[1:]:
            key=re.search(r'\.env\((\w+), "1"\)',body)
            if not key or key[1] not in env: continue
            name=re.search(r'fn (\w+)\(',body)[1]
            parent='origin_tests::closed::'+(module+'::' if module else '')+name
            target=re.search(r'let name =\s*"(origin_tests::[\w:]+)"',body)[1]
            expected=re.search(r'said.contains\("(the close [^"]+)"\)',body)[1]
            command=['cargo','test','--offline','--locked','-p','exact-session','--lib','--','--exact',target,'--nocapture']
            flag=env[key[1]]
            p=subprocess.run(command,cwd=work/'tree',env={**os.environ,flag:'1','SES_ORIGIN_AUDIT':'1'},
                stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (work/(flag+'.log')).write_text(p.stdout)
            calls=sorted(set(re.findall(r'@call=(ses_origin_\w+)',p.stdout)))
            ok=p.returncode!=0 and expected in p.stdout and '1 failed' in p.stdout and bool(calls)
            rows[parent]=dict(command=flag+'=1 SES_ORIGIN_AUDIT=1 '+' '.join(command),exit=p.returncode,
                              expected=expected,matched=ok,entries=calls)
            if not ok: rows[parent]['output']=p.stdout[-2000:].replace(str(work.parent.parent),'$SCRATCH')
    assert len(rows)==4
    return rows

def path_probe(work):
    case='invalid_collection_identity_or_data_path_precedes_carrier_and_socket_claim'
    cmd=['cargo','test','--offline','--locked','-p','exact-session','--test','origin_module','--','--exact',case,'--nocapture']
    row={'command':' '.join(cmd)}
    for mode in ('control','bypass'):
        env=dict(os.environ,SES_ORIGIN_AUDIT='1')
        if mode=='bypass': env['SES_ORIGIN_DROP']='ses_origin_directory'
        run=subprocess.run(cmd,cwd=work/'tree',env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('directory_'+mode+'.log')).write_text(run.stdout)
        ok=(run.returncode!=0 and 'omitted ses_origin_directory' in run.stdout and '1 failed' in run.stdout
            if mode=='bypass' else run.returncode==0 and '@call=ses_origin_directory' in run.stdout and '1 passed' in run.stdout)
        row[mode]=dict(exit=run.returncode,matched=ok)
        if not ok: row[mode]['output']=run.stdout[-2000:].replace(str(work.parent.parent),'$SCRATCH')
    return row
