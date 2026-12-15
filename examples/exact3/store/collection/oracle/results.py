"""Check that the typed adapters actually consume successful K results."""
from pathlib import Path
import os
import re
import subprocess

# Bindings return Ok even in the changed runs. A Rust fallback triggered
# by an FFI error cannot make these controls pass.
CASES = {
    'cover': ('col_cover_read','7 true', [
        ('dst[0]=23','23 true'), ('out_ret=1','7 false'), ('out_ret=0','damaged')]),
    'origin': ('col_origin_decode','7 11 13', [
        ('dst[0]=23','23 11 13'), ('dst[1]=23','7 23 13'), ('dst[2]=23','7 11 23'),
        ('out_ret=1','7 none'), ('out_ret=0','damaged')]),
    'cut': ('col_change_cut','[97, 98]', [('out_ret=1','[97]')]),
    'intersects': ('spans_intersects','true',[('return Ok(false)','false')]),
    # The observable result of forget is the change to the session.
    'forget': ('writes_forget','0',[('return Ok(true)','1')]),
}


def substitute(base):
    for case,(name,_,changes) in CASES.items():
        module, method = name.split('_',1)
        owner = module in ('writes','spans')
        path = base/((module if owner else 'lib')+'.rs')
        src = path.read_text()
        pos = src.index('pub fn '+('r#'+method if owner else name)+'(')
        if owner:
            # Suppress the write effect or substitute a successful query.
            pos = src.index('let pair = unsafe',pos)
        else:
            pos = src.index('Ok(out_ret)',pos)
            assert 'LaserError::from_status(st)?;' in src[src.rindex('pub fn ',0,pos):pos]
        patch = ''
        for i,(change,_) in enumerate(changes):
            patch += f'''
        if std::env::var("COL_ALTER").as_deref() == Ok("{case}{i}") {{
            eprintln!("SUBSTITUTE {case}{i}");
            {change};
        }}
'''
        path.write_text(src[:pos]+patch+src[pos:])


def observations(log):
    records = re.findall(r'^RESULT (\w+) (.*)$',log,re.M)
    assert len(records)==len(dict(records)),records
    return dict(records)


def verify(stock, root, run):
    s = root.parent
    base = root/'store/col-boundary'
    saved = {p:p.read_bytes() for p in [base/'lib.rs', base/'spans.rs', base/'writes.rs']}
    assert 'COL_ALTER' not in os.environ
    expected = {key:v[1] for key,v in CASES.items()}
    try:
        for project in [stock,root]:
            for part in Path('oracle/results.rs').read_text().split('// module ')[1:]:
                path, body = part.split('\n',1)
                p = project/'store/collection/src'/(path+'.rs')
                saved[p] = p.read_bytes()
                p.write_text(p.read_text()+'\n'+body)
            if project==root:
                substitute(base)
            log = project.name+'-results.log'
            run('cargo','test','--offline','--locked','-p','exact-collection','--lib',
                'observe_','--','--nocapture','--test-threads=1',cwd=project,log=log)
            output = (s/log).read_text()
            assert observations(output)==expected,output[-1500:]
        [binary] = re.findall(r'^ +Running .*?\((.*)\)$',output,re.M)
        proof = {}
        for case,(name,normal,changes) in CASES.items():
            [test] = re.findall(r'^test (\S+::observe_'+case+r') \.\.\. ok$',output,re.M)
            proof[name] = dict(test=test,normal=normal,substitutions=[])
            for i,(change,value) in enumerate(changes):
                key = case+str(i)
                proc = subprocess.run([root/binary,'--exact',test,'--nocapture'],
                    cwd=root/'store/collection',env=dict(os.environ,COL_ALTER=key),
                    capture_output=True,text=True,timeout=60)
                trace = proc.stdout+proc.stderr
                (s/('result-'+key+'.log')).write_text(trace)
                assert not proc.returncode and '1 passed' in trace,trace
                assert f'SUBSTITUTE {key}\n' in trace,(name,'binding bypassed',trace)
                assert value!=normal and observations(trace)=={case:value},(name,'result discarded',trace)
                proof[name]['substitutions'].append(dict(change=change,observed=value))
        print('Typed result substitutions:',sum(len(v['substitutions']) for v in proof.values()),flush=True)
        return proof
    finally:
        for path, data in saved.items():
            path.write_bytes(data)
