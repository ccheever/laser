"""Run the selected file's reachable replays first, then all three test arms."""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path
from inputs import replay, extra_tests, port_tests, complete
from deps import join

def parts(text):
    sections=re.split(r'(?m)(?=^(?:pub )?(?:fn|record|const|sum) )',text)
    return {re.match(r'(?:pub )?\w+ (\w+)',p)[1]:p for p in sections[1:]}

def selected(src,tests,file):
    # Keep exactly the tests which call the target, including indirect
    # calls through other K files. Retain their complete definition graph.
    symbols=parts(src+'\n'+tests)
    deps={k:set(re.findall(r'\b\w+\b',re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"','',v))) & symbols.keys()
          for k,v in symbols.items()}
    target=set(parts(Path(file).read_text()))
    needed=set()
    names=[]
    for name in symbols:
        if not name.startswith('test_sw_'): continue
        seen=set()
        todo=[name]
        while todo:
            k=todo.pop()
            if k in seen: continue
            seen.add(k)
            todo.extend(deps[k]-seen)
        if seen & target:
            names.append(name)
            needed.update(seen)
    assert names,file
    return '\n'.join(v for k,v in symbols.items() if k in needed),names

def fast(src,tests,file,folder):
    code,names=selected(src,tests,file)
    path=folder/'fast.lsrk'
    path.write_text(code)
    wasm=folder/'fast.wasm'
    args=[os.environ['LASER'],'build',path,'--dev','--lean','--target=wasm32','-o',wasm]
    for name in names: args+=['--wasm-export','laser_'+name]
    build=subprocess.run(args,capture_output=True,text=True)
    if build.returncode:
        # Defer compiler failures to the full translation unit.
        return 0
    try:
        p=subprocess.run(['node','oracle/wasm.mjs',wasm],capture_output=True,text=True,timeout=20)
    except subprocess.TimeoutExpired:
        return 0
    if p.returncode:
        # Only a test refusal or a K trap can reject at this stage.
        return int(any(name in p.stderr for name in names))
    assert int(p.stdout)==len(names)
    return 0

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
    src=join('\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk'))))
    tests=replay(Path('oracle/vectors.jsonl').read_text())+extra_tests()+port_tests()
    if len(sys.argv)>1:
        raise SystemExit(fast(src,tests,sys.argv[1],Path(folder)))
    path=Path(folder)/'mutant.lsrk'
    path.write_text(src+'\n'+tests)
    child=os.environ.copy()
    if sys.platform=='darwin': child['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    result=subprocess.run([child['LASER'],'test',path,'--json'],env=child,capture_output=True,text=True)
    if result.stdout.strip():
        entries=json.loads(result.stdout)['entries']
        if any(entry['status']=='invalidated' for entry in entries):
            (Path(os.environ['CARGO_TARGET_DIR'])/'session-web/invalidated').touch()
    if result.returncode==0:
        complete(result,path)
    print(result.stdout)
    raise SystemExit(result.returncode)
