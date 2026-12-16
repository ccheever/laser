import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
work = Path(tempfile.mkdtemp())
laser = os.environ['LASER']
native = os.environ.copy()
if sys.platform == 'darwin':
    sdks = sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
    if sdks:
        native['SDKROOT'] = os.getenv('AT_SDKROOT') or str(sdks[0])
mode = sys.argv[1:] or ['check']
commands = []

def run(*args, cwd=work, env=None):
    cmd = list(map(str,args))
    commands.append(" ".join(cmd).replace(str(root)+"/","").replace(laser,'laser').replace(str(work)+"/",""))
    proc = subprocess.run(cmd,env=env,cwd=cwd,capture_output=True,text=True)
    if proc.returncode:
        print(commands[-1],proc.stdout[:1200],proc.stderr[-1800:], flush=True)
        sys.exit(proc.returncode)
    return proc.stdout + (proc.stderr if cmd[0]==laser and 'build' in cmd else '')

def lit(s):
    if isinstance(s,str): s=s.encode()
    return 'b"' + ''.join(f'\\x{c:02x}' for c in s) + '"'

def test(name,body):
    return f'pub fn test_at_navigation_{name}() -> bool:\n\tfacets fuel\n\t'+body.replace('\n','\n\t')+'\n\n'

def applier():
    for i,line in enumerate(Path('oracle/applier.tsv').read_text().splitlines()):
        name,raw,answer=line.split('\t')
        payload=bytes.fromhex(raw)
        expected=bytes.fromhex(answer) if not answer.startswith('-') else None
        n=len(expected) if expected else 1
        call=f'at_navigation_{name}(src: {lit(payload)}, edit dst: buf.as_mut_slice())'
        body=f'var buf: FixedArray[u8,{n}]=fixed_new()\n'
        if expected:
            body+=f'return {call}=={n} and buf.as_slice().eq_at(0,{lit(expected)})'
        else:
            body+=f'buf[0]=42\nreturn {call}=={answer} and buf[0]==42'
        yield test(name+'_'+str(i),body)
        if expected and len(payload)<100:
            yield test('short_'+name+str(i), f'var buf: FixedArray[u8,{n-1}]=fixed_new()\nbuf[0]=36\nreturn {call}==-4 and buf[0]==36')
    yield test('invalid_text','var buf: FixedArray[u8,1]=fixed_new()\nreturn at_navigation_scene(src: b"\\xff", edit dst: buf.as_mut_slice())==-3')

def build(file,*args):
    log=run(laser,'build',file,'--release','--lean',*args,env=native)
    print(log[:175],flush=True)
    a,b=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    return dict(command=commands[-1],approved=a,residual=b-a)

def main():
    snapshots=Path('../../../base/snapshot')
    for f in Path('vendor/base').glob('*.lsrk'):
        if snapshots.exists():
            latest=max(p for p in snapshots.iterdir() if p.name.isdigit())
            assert f.read_bytes()==(latest/f.name).read_bytes(),f
            print(f,'matches',latest.name)
        shutil.copyfile(f,work/f.name)
    files=Path('order').read_text().splitlines()
    source='\n'.join(Path(f).read_text() for f in files)
    (work/'navigation.lsrk').write_text(source)
    if mode==['bench']:
        from bench import bench
        build('navigation.lsrk','--static-lib','libnavigation.a','--emit-abi','abi')
        return bench(run,work)
    if mode==['check']:
        import workspace
        workspace.stock()
        assert workspace.harvest(run,work)==Path('oracle/answers.jsonl').read_bytes()

        run('rustc','--edition','2021',root/'oracle/applier.rs','-o','extract')
        assert run('./extract')==Path('oracle/applier.tsv').read_text()
        lean=build('navigation.lsrk','--static-lib','libnavigation.a','--emit-abi','abi')
    from cases import case
    rows=list(map(json.loads,Path("oracle/answers.jsonl").read_text().splitlines()))
    guards=Path("oracle/guards.lsrk").read_text()
    generated=[(r[0],test(r[0]+str(i),case(r,lit))) for i,r in enumerate(rows)]
    if mode==['survey']:
        from sweep import sweep
        for f,kinds in [('applier.lsrk',[]),('attributes.lsrk',['attr']),('observations.lsrk',['wake','delta','margin','work']),('paint.lsrk',['label','near'])]:
            program=Path(f).read_text()
            if 'attr' in kinds: program='from "text.lsrk" import base_find, base_validate\n'+program
            checks=''.join(applier()) if not kinds else ''.join(body for kind,body in generated if kind in kinds)
            checks+=''.join('pub fn test_at_navigation_'+part for part in guards.split('pub fn test_at_navigation_')[1:] if part.split('_')[0] in kinds)
            print(sweep(f,program,checks,work,native,True),flush=True)
        return
    for dep in "geometry values codec vendor/location/store vendor/location/url location table index chain router".split():
        path=Path("vendor/route")/(dep+".lsrk")
        if snapshots.exists(): assert path.read_bytes()==(Path("../../../route")/(dep+".lsrk")).read_bytes()
        source+='\n'+re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),path.read_text(),flags=re.M)
    source+='\n'+Path("oracle/trace.lsrk").read_text()
    tests=''.join(applier())+''.join(body for _,body in generated)+guards
    count=(source+tests).count('pub fn test_')
    (work/'tests.lsrk').write_text(source+'\n'+tests)
    report=json.loads(run(laser,'test','tests.lsrk','--json','--pilot-fuel','200000000',env=native))
    print("expected",count,"passed",report["passed"],"failed",report["failed"])
    assert report['ok'] and report['passed']==count and not report['failed']
    assert [(e['path'],e['status']) for e in report['entries']]==[('tests.lsrk','complete')]
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    print(count,'three-arm tests passed',flush=True)
    if mode==['replay']: return
    (work/'portable.lsrk').write_text((source+'\n'+tests).replace('pub fn test_', '@export_abi\npub fn test_'))
    wasm=build('portable.lsrk','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','tests.wasm')
    print(run('node',root/'oracle/wasm.js',count))
    version=run(laser,'--version').strip()
    assert os.environ['K_PIN'] in version
    evidence=dict(exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],laser=version,
                  rustc=run('rustc','--version').strip(),host=platform.platform(),commands=commands,
                  rung1=lean,rung2=dict(passed=count,arms=report['arms'],wasm=dict(passed=count,**wasm)),
                  rung3=dict(passed=0))
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

main()
shutil.rmtree(work)
