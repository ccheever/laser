"""Use stock vectors for the generated owner ABI as well as K unit tests."""
from pathlib import Path
import json
import os
import subprocess


def exercise(work,abi):
    cases=[]
    for line in Path('oracle/vectors.jsonl').read_text().splitlines():
        name,*args=json.loads(line)
        if name in ('builder','scope','resource_scope'):
            params=','.join(('&' if isinstance(x,list) else '')+str(x) for x in args)
            cases.append(f'{name}(&fault,{params});')
    assert cases
    source=work/'mount_cases.rs'
    source.write_text('fn main(){let fault=std::env::args().nth(1).unwrap_or_default();\n'
                      +'\n'.join(cases)+'\n}\n')
    program=work/'mount_cases'
    command=['rustc','--edition=2021','-Awarnings','oracle/mount.rs','-L',str(abi),
             '-lstatic=snapshot_mount','-lstatic=snapshot_builder','-o',str(program)]
    subprocess.run(command,check=True,env=dict(os.environ,SNAPSHOT_ABI=str(abi),SNAPSHOT_CASES=str(source)))
    subprocess.run([program],check=True)
    refused=[]
    for kind,reason in [('binding','scope'),('operation','operation'),('tail','resource'),('resource','resource'),('mutation','mutation')]:
        for action in ('omit','replace'):
            name=action+'-'+kind
            result=subprocess.run([program,name],text=True,capture_output=True)
            assert result.returncode and f'stock {reason} mismatch' in result.stderr, (name,result.stderr)
            refused.append(name)
    result=dict(vectors=len(cases),refused=refused)
    print('Projection ABI',result,flush=True)
    return result
