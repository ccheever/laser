"""Exercise the real walk entry and inspect its panic payload in both configurations."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

def probe(workspace, scratch, integrated, delivery):
    flags=['--cfg','exact_kinematic_delivery_refusals'] if delivery else []
    cargo=['cargo','rustc','--offline','--locked','--message-format=json','--lib',
           '-p','exact-game-physics-kinematic','--',*flags]
    build=subprocess.run(cargo,cwd=workspace,text=True,stdout=subprocess.PIPE)
    libs={}
    paths=set()
    for line in build.stdout.splitlines():
        m=json.loads(line)
        if m['reason']=='compiler-message' and m['message']['level']=='error':
            print(m['message']['rendered'])
        if m['reason']!='compiler-artifact': continue
        for path in map(Path,m['filenames']):
            if path.suffix in {'.rlib','.rmeta','.so','.dylib'}: paths.add(path.parent)
            if path.suffix=='.rlib': libs[m['target']['name']]=path
    build.check_returncode()
    binary=scratch/'refusal_probe'
    args=['rustc','--edition=2021',*flags,Path('oracle/adapter/refusal_probe.rs').resolve(),'-o',binary]
    for path in sorted(paths): args.extend(['-L','dependency='+str(path)])
    for key in ('core','collide','spatial','physics_kinematic'):
        name='exact_game_'+key
        args.extend(['--extern',name+'='+str(libs[name])])
    subprocess.run(args,cwd=workspace,check=True)
    r=subprocess.run([binary],capture_output=True,text=True)
    assert r.returncode==0 and len(r.stdout.splitlines())==2,(r.stdout,r.stderr)
    assert ('K_CALL[' in r.stderr)==integrated,r.stderr
    if integrated:
        for entry in ['kin_refusal','kin_reason','kin_reason_code' if delivery else 'kin_sentence']:
            assert f'K_CALL[main][{entry}]' in r.stderr,r.stderr
        if delivery:
            bad=subprocess.run([binary],capture_output=True,text=True,env={**os.environ,'FAULT_kin_reason':'1'})
            assert bad.returncode and 'K_FAULT[kin_reason]' in bad.stderr and 'E0320 float mask' in bad.stderr,bad.stderr
    return r.stdout, cargo

def compare(stock,overlay,scratch):
    evidence={}
    for delivery in [False,True]:
        reference,cmd=probe(stock,scratch,False,delivery)
        actual,_=probe(overlay,scratch,True,delivery)
        assert actual==reference,(actual,reference)
        evidence['delivery' if delivery else 'development']=dict(
            command=' '.join(cmd),walks=2,sha256=hashlib.sha256(actual.encode()).hexdigest())
    evidence['delivery'].update(float_mask=252,arguments=10,nested={'E0326':0,'E0327':3},refused_mask=248)
    return evidence
