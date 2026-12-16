import extended
import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'forma_server'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
rust = Path(env['RUST_TREE']).resolve() / 'contract/cli'
laser = env['LASER']
report = dict(host=platform.platform(), exact3_pin=env['EXACT3_PIN'],
              compiler_pin=subprocess.check_output([laser,'--version'], text=True).split('git=')[1].split()[0],
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
              rungs={'1':[], '2':[], '3':[]})

def save():
    Path('evidence.json').write_text(json.dumps(report, indent=2)+'\n')

def run(rung, *cmd, cwd=work):
    command=' '.join(str(x) for x in cmd).replace(laser,'$LASER').replace(str(root),'$GROUP')
    print(command)
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    rec=dict(command=command,exit=p.returncode)
    report['rungs'][str(rung)].append(rec)
    if p.returncode:
        rec['failure']=p.stdout[-3000:]
        save()
        sys.exit(rec['failure'])
    if m:=re.search(r'(?:LEAN |  )(\d+)/(\d+)',p.stdout):
        rec.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if cmd[0]==laser and cmd[1]=='test':
        obj=json.loads(p.stdout)
        [entry]=obj['entries']
        assert obj['ok'] and not obj['entry_errors'] and entry['status']=='complete' and entry['path']==cmd[2]
        expected=re.findall(r'(?m)^pub fn (test_\w+)\(', (work/cmd[2]).read_text())
        assert sorted(expected)==sorted(t['name'] for t in entry['tests'] if t['status']=='passed')
        assert len(expected)==obj['passed']>0
        rec['passed']=len(expected)
    print(rec)
    return p.stdout

def lit(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def capture():
    src=(rust/'src/forma_serve.rs').read_text()
    tests=(rust/'tests/it/forma_serve.rs').read_text()
    small=tests[tests.index('const SMALL:'):].split('";',1)[0]+'";'
    (work/'reference.rs').write_text(small+'\n'+src[src.index('fn read_line('):src.index('/// The digest')])
    shutil.copy('oracle/capture.rs',work)
    extended.tools(rust,work,report)
    run(2,'rustc','--edition=2021','@link.rsp','capture.rs' ,'-o','capture')
    return run(2,'./capture')

def replay(vectors):
    tests=[]
    for i,row in enumerate(vectors.splitlines()):
        if not row.startswith('line '):
            tests.append(extended.replay(i,row,lit))
            continue
        kind,x,limit,status,consumed,y=row.split(' ')
        s=bytes.fromhex(x)
        ans=bytes.fromhex(y)
        lines=[f'pub fn test_cli_fs_line_{i}() -> bool:', 'facets fuel',
               'var state: FixedArray[u32,3]=fixed_new()',
               f'var line: FixedArray[u8,{max(1,len(s))}]=fixed_new()']
        for at in range(0,len(s)+3,3):
            chunk=s[at:at+3]
            done=b'\n' in chunk or not chunk
            tag=status if done else '0'
            lines.append(f'if cli_forma_serve_run(chunk: {lit(chunk)}, limit: {limit}, edit state: state.as_mut_slice(), edit line: line.as_mut_slice())!={tag}: return false')
            lines.append(f'if state[2]!={int(consumed)-min(at,len(s)) if done else len(chunk)}: return false')
            if done: break
        lines.append(f'return state[0]=={len(ans)} and line.as_slice().eq_at(0,{lit(ans)})')
        tests.append('\n\t'.join(lines))
    return '\n'.join(tests)+'\n'

if __name__!='__main__':
    pass
else:
    latest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
    for f in Path('vendor/base').glob('*.lsrk'):
        assert f.read_bytes()==(latest/f.name).read_bytes(), f
        shutil.copy(f,work)
    for f in Path('vendor/forma_emit').glob('*.lsrk'):
        assert f.read_bytes()==(Path('../forma_emit')/f.name).read_bytes(), f
    print('base snapshot',latest.name)
    report['base_snapshot']=latest.name
    src='\n'.join(Path(p).read_text() for p in ['imports']+Path('order').read_text().split())
    (work/'server.lsrk').write_text(src)
    run(1,laser,'build','server.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libserver.a')
    vectors=capture()
    path=Path('oracle/vectors.txt')
    if sys.argv[1:]==['capture']: path.write_text(vectors)
    assert path.read_text()==vectors
    report['vectors']=len(vectors.splitlines())
    tests=replay(vectors)+Path('oracle/misuse.lsrk').read_text()
    (work/'tests.lsrk').write_text(src+tests)
    run(2,laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000')
    from fast import wasm
    report["wasm"]=wasm(work,src,tests,run)
    save()
    if sys.argv[1:]==['bench']:
        shutil.copy('oracle/adapter/line.rs',work)
        shutil.copy('oracle/bench.rs',work)
        run(2,'rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=server','-o','bench')
        result=run(2,'./bench')
        print(result)
        Path('samples.txt').write_text(result)
