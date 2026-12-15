import os, pathlib, platform, subprocess, json, re
D=pathlib.Path(os.environ['D'])
K=pathlib.Path(os.environ['KPORT'])
laser=os.environ['LASER']
result={'compiler':(K/'compiler-pin').read_text().strip(),'exact3':(K/'exact3-pin').read_text().strip(),'host':platform.platform(),'rungs':{'1':[],'2':[],'3':[]}}
def save():
    pathlib.Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
def run(rung,*args):
    cmd=list(map(str,args))
    print(*cmd,flush=True)
    p=subprocess.run(cmd,capture_output=True,text=True)
    log=p.stdout+p.stderr
    (D/f'run-{rung}-{len(result["rungs"][str(rung)])}.log').write_text(log)
    lines=[x for x in log.splitlines() if re.search(r'passed|CheckIr sites approved|LEAN \d+|matched|vectors|replayed|refused|failed|^error',x)]
    entry={'command':' '.join(cmd),'exit':p.returncode,'counts':lines[:15]}
    if p.returncode:entry['output']=log[-1200:]
    result['rungs'][str(rung)].append(entry)
    save()
    print('\n'.join(lines[:8]),flush=True)
    if p.returncode:raise SystemExit(log[-1200:])
    return log
save()
run(2,'bash','oracle/ref.sh')
run(2,'bash','oracle/capture.sh')
files=['offsets','video','unicode','base','block','dest','inline','url','segment','style','wire','edit','newline','selection','entry','oracle/replay']
src='\n'.join(pathlib.Path(x+'.lsrk').read_text() for x in files)
md=D/'md.lsrk'
md.write_text(src)
run(1,laser,'verify',md,'--lean')
run(1,laser,'build',md,'--target=native64','--release','--lean','--emit-abi',D/'k')
run(2,'clang','-O3','-ffp-contract=off','-dynamiclib',D/'k/md.c','-o',D/'lib.dylib')
ops='1 2 3 4 5 6 8 9'.split()+list(map(str,range(21,38)))
os.environ['NOATOMS']='1'
run(2,'python3','oracle/check.py',*ops)
os.environ['LIMIT']='60'
run(2,'python3','oracle/vectors.py',*ops)
test=D/'test.lsrk'
test.write_text(src+'\n'+pathlib.Path('reader_test.lsrk').read_text()+(D/'vectors.lsrk').read_text())
run(2,laser,'test',test)
