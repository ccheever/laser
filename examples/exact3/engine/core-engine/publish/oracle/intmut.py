"""Link the auditor's changes independently into a disposable engine."""
from pathlib import Path as P
import json, os, shutil, subprocess
from adapter.install import install, package, bindings, write
from run import laser, run, source_code, rust, work, abi
import sites

# Use the commands sub-tree to leave the normal and joint checks untouched.
tree=work/'commands/tree'
src=tree/package/'src'
code=source_code()
assert code==(work/'publish.lsrk').read_text()
base=json.loads((work/'commands.json').read_text())
info=dict(sha256=base['sha256'],compiler=run(laser,'--version').strip(),trials={})
order='\tif shown_session!=session: return 5\n\tif shown_generation!=generation: return 6'
edits=[
 ('M02',order,'\n'.join(reversed(order.splitlines())),'receipt_checks_session_before_generation'),
 ('M09','return a==b or (x==0 and y==0)','return a==b','zero_sign_alone_is_not_a_scene_change'),
 ('M10','\tif revision!=0 and state[3]==revision: return 0\n','','repeated_receipt_does_not_consume_the_next_flight')]
folder=work/'intmut'
folder.mkdir(exist_ok=True)

def suite(name,case,negative):
    log=folder/(name+'.log')
    with log.open('w') as out:
        result=subprocess.run(['cargo','test','--offline','--locked','-p','exact-core-engine',
            '--lib','--',case],cwd=tree,stdout=out,stderr=subprocess.STDOUT)
    text=log.read_text()
    assert result.returncode==(101 if negative else 0),text[-1800:]
    if negative:
        assert 'test '+case+' ... FAILED' in text,text[-1800:]
    else:
        for *_,test in edits: assert 'test publication_guards::'+test+' ... ok' in text
    info['trials'][name]=dict(case=case,exit=result.returncode)
    print(name,case,result.returncode,flush=True)

install(rust,tree,abi)
sites.check(sites.read(tree))
suite('positive','publication_guards::',False)
try:
    for name,old,new,case in edits:
        assert code.count(old)==1
        dest=folder/name
        dest.mkdir(exist_ok=True)
        path=dest/'publish.lsrk'
        path.write_text(code.replace(old,new))
        run(laser,'build',path,'--owner','CePublishQueue','--lean','--release',
            '--emit-abi',dest,'--static-lib',dest/'libpublish.a')
        for file in ('libview.a','view.rs'): shutil.copy(abi/file,dest/file)
        install(rust,tree,dest)
        sites.check(sites.read(tree))
        suite(name,'publication_guards::'+case,True)
finally:
    install(rust,tree,abi)
(work/'integrated-mutants.json').write_text(json.dumps(info,indent=2)+'\n')
