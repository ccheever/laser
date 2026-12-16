"""Mutation schemata. Lower each TSV edit to an isolated branch at its
original source site. Select exactly one edit per fresh Wasm instance.
Selector zero must pass the entire differential before seeding faults.
"""
import csv
import os
from pathlib import Path
import subprocess
from join import source


def instrument(body, table):
    for i,(path,label,before,after) in enumerate(table,1):
        chunk=Path(path).read_text()
        assert chunk.count(before)==1 and before!=after,label
        line,=[v for v in chunk.splitlines() if before in v]
        header=chunk[:chunk.index(before)].split('\nfn ')[-1].split('(')[0]
        if header.startswith('fn '): header=header[3:]
        at=body.index('fn '+header+'(')
        point=body.index('\n'+line+'\n',at)+1
        assert 'fn ' not in body[at+3:point],(label,line)
        prefix=line[:len(line)-len(line.lstrip())]
        stmt=line.strip()
        key='s[120]' if path!='abi.lsrk' else 'm[10]'
        if label=='gesture threshold':
            key='selector'
            body=body.replace('wm_constant(i: u64)','wm_constant(i,selector: u64)').replace(
                'wm_constant(id)','wm_constant(i: id,selector: m[10])')
            point+=len(',selector')
        cond=key+'=='+str(i)
        if stmt.endswith(':'):
            lead, test=stmt.split('if ',1)
            change=test[:-1].replace(before[3:-1],after[3:-1])
            assert test[:-1]!=change
            result=f'{lead}if ({cond} and ({change})) or (not ({cond}) and ({test[:-1]})):'
        else:
            lead=''
            if stmt.startswith(('if ','else if ')):
                lead,stmt=stmt.split(': ',1)
                if before.startswith('if '):
                    # A complete one-line conditional including its action.
                    stmt=line.strip()
                    lead=''
                elif before not in stmt:
                    old,new=before.split(': ')[0],after.split(': ')[0]
                    result=f'if ({cond} and ({lead[3:].replace(old,new)})) or (not ({cond}) and ({lead[3:]})): '+stmt
                    body=body[:point]+prefix+result+body[point+len(line):]
                    continue
                else:
                    lead=lead+':\n'+prefix+'\t'
            changed=stmt.replace(before,after)
            assert stmt!=changed,(label,stmt)
            indent=prefix+('\t' if lead else '')
            if stmt.startswith('let '):
                var=stmt[4:].split('=')[0]
                default='0' if var=='n' else '0.0'
                if var=='environment': default='false'
                lead+=f'var {var}={default}\n'+indent
                stmt,changed=stmt[4:],changed[4:]
            result=f'{lead}if {cond}:\n{indent}\t{changed}\n{indent}else:\n{indent}\t{stmt}'
        body=body[:point]+prefix+result+body[point+len(line):]
    return body


def mutants(work,laser,stock):
    table=list(csv.reader(Path('oracle/behavior.tsv').read_text().splitlines(),delimiter='\t'))
    src=work/'mutations.lsrk'
    src.write_text(instrument(source(),table))
    shim=work/'mutations.c'
    adapter=Path('oracle/adapter/wasm.c').read_text().replace('meta[10]','meta[11]').replace('{meta,10}', '{meta,11}')
    adapter=adapter.replace('if(laser_wm_abi','if(capacity[0]>120) ((U*)loan[0])[120]=meta[10];\n        if(laser_wm_abi')
    skip=len(table)+1
    adapter=adapter.replace('    U r;',f'    if(meta[10]=={skip}) return 0;\n    U r;')
    shim.write_text(adapter+'\nEXPORT(void,seed)(I fault){meta[10]=fault;}\n')
    wasm=work/'mutations.wasm'
    cmd=[laser,"build",str(src),"--release","--lean","--target=wasm32","--wasm-ld-arg","-zstack-size=1048576","--wasm-shim",str(shim),"-o",str(wasm)]
    p=subprocess.run(cmd,capture_output=True,text=True)
    assert not p.returncode,(p.stdout[-800:],p.stderr[-800:])
    results={}
    for i,label in enumerate(['control']+[r[1] for r in table]+['skip browser adapter']):
        test=['node','--v8-pool-size=1','oracle/wasm.mjs',str(stock),str(wasm)]
        env=dict(os.environ, WM_FAULT=str(i), UV_THREADPOOL_SIZE='1')
        try:
            p=subprocess.run(test,capture_output=True,text=True,env=env,timeout=600)
        except subprocess.TimeoutExpired:
            print('Node timed out for',label,'retrying in a fresh process',flush=True)
            p=subprocess.run(test,capture_output=True,text=True,env=env,timeout=600)
        (work/('mutation'+str(i)+'.log')).write_text(p.stderr)
        if i==0:
            assert p.returncode==0,p.stderr
            continue
        failed=p.returncode!=0 and 'AssertionError' in p.stderr
        print(i,label,'refused' if failed else 'SURVIVED',flush=True)
        results[label]=failed
    return results
