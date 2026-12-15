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
    lines=[x for x in log.splitlines() if re.search(r'^(test result:|3-arm|matched|replayed|refused|verify |[0-9]+ vectors|error)|CheckIr sites approved|LEAN [0-9]+',x)]
    entry={'command':' '.join(cmd),'exit':p.returncode,'counts':[x[:1200] for x in lines[:15]]}
    if p.returncode:entry['output']=log[-1200:]
    result['rungs'][str(rung)].append(entry)
    save()
    print('\n'.join(x[:800] for x in lines[:8]),flush=True)
    if p.returncode:raise SystemExit(log[-1200:])
    return log
save()
run(2,'bash','oracle/ref.sh')
run(2,'bash','oracle/capture.sh')
files=['offsets','video','unicode','base','block','dest','inline','url','segment','style','json','atoms','pieces','reply','wire','values','edit','newline','selection','entry','oracle/replay']
src='\n'.join(pathlib.Path(x+'.lsrk').read_text() for x in files)
md=D/'md.lsrk'
md.write_text(src)
run(1,laser,'verify',md,'--lean')
run(1,laser,'build',md,'--target=native64','--release','--lean','--emit-abi',D/'k')
run(2,'clang','-O3','-ffp-contract=off','-dynamiclib',D/'k/md.c','-o',D/'lib.dylib')
run(2,'python3','oracle/check.py')
run(2,'python3','oracle/vectors.py')
words,count,pilot=(D/'sizes').read_text().split()
run(2,laser,'build',md,'--target=wasm32','--release','--lean','-o',D/'md.wasm')
run(2,'node','oracle/wasm.js',D/'md.wasm',D/'vectors.bin',words,count)
run(2,laser,'build',md,'--target=native64','--release','--lean','--force-all-checks','--emit-abi',D/'checked')
run(2,'clang','-O1','-ffp-contract=off','-fsanitize=address,undefined','-fno-sanitize-recover=all','-I',D/'checked',D/'checked/md.c','oracle/replay.c','-o',D/'checked-test')
run(2,D/'checked-test',D/'vectors.bin',words,count)
test=D/'test.lsrk'
test.write_text(src+'\n'+pathlib.Path('reader_test.lsrk').read_text()+(D/'vectors.lsrk').read_text())
run(2,laser,'test',test)
result['vectors'] = dict(total=int(count), pilot=int(pilot), words=int(words),
                         pilot_limit="FixedArray <= 1048576 words, fuel 5000000 per test. See research.md.")
save()
run(2,'python3','oracle/mutations.py')

run(3,'bash','oracle/adapter/run.sh')
