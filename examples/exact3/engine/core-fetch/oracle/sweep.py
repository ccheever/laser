"""Replay committed answers in kmutate's copy. Compile only reachable K."""
import os, re, sys, subprocess, hashlib, json
from pathlib import Path
from join import joined, diagnostic
from tempfile import TemporaryDirectory

def prune(src, names):
    blocks = {}
    for chunk in re.split(r'(?m)(?=^(?:pub )?(?:fn|record|sum|const) )', src):
        if not (m:=re.match(r'(?:pub )?(?:fn|record|sum|const) (\w+)',chunk)):
            continue
        name=m[1]
        assert name not in blocks, name
        blocks[name]=chunk.split('\n@export_abi')[0].strip()
    live=set()
    todo=list(names)
    while todo:
        key=todo.pop()
        if key in live: continue
        live.add(key)
        todo.extend(set(re.findall(r'\b\w+\b',blocks[key])) & blocks.keys() - live)
    return '\n\n'.join(('@export_abi\n' if k in names else '')+v for k,v in blocks.items() if k in live)+'\n'

def frames():
    import gzip
    data=gzip.decompress(Path('oracle/compact.gz').read_bytes())
    pos=0
    for line in Path('oracle/vectors.jsonl').read_text().splitlines():
        case=json.loads(line)
        if not case['three_arm']: continue
        start=pos
        for _ in range(5):
            pos+=4+int.from_bytes(data[pos:pos+4],'little')
        assert hashlib.sha256(data[start:pos]).hexdigest()==case['digest']
    assert pos==len(data)>0
    return data

def run(group,dir):
    probes=Path('oracle/probes/'+group+'.lsrk')
    suite=probes.read_text() if probes.exists() else ''
    data=None
    native=group=='failure'
    src=diagnostic() if native else joined()
    if group in ('bound','fields','types','select','listed','paged','library'):
        data=frames()
        src+='\n'+Path('oracle/replay.lsrk').read_text()
        suite+='\n'+Path('oracle/refusal.lsrk').read_text()
    if group in ('paged','url','link','request','failure'):
        suite+='\n'+Path('oracle/km/'+group+'.lsrk').read_text()
    if group=='request':
        suite+='\n'+Path('oracle/km/request_more.lsrk').read_text()
    tests=re.findall(r'(?m)^pub fn (test_fetch_\w+)\(',suite)
    names=tests+(['fetch_replay'] if data else [])
    unit=prune(src+'\n'+suite,names)
    (dir/'unit.lsrk').write_text(unit)
    subprocess.run([os.environ['LASER'],'build','unit.lsrk','--dev','--lean','--force-all-checks','--emit-abi','abi','--static-lib','libunit.a',*(['--target=native64'] if native else [])],cwd=dir,stdout=subprocess.DEVNULL,check=True)
    driver=Path('oracle/sweep.c').read_text() if data else '#include "unit.h"\nint main(void) {return 0;}'
    checks='\n'.join(f'if (laser_{name}(&ok) || !ok) {{fprintf(stderr, "{name} failed\\n"); return 1;}}' for name in tests)
    (dir/'driver.c').write_text('#include <stdio.h>\n'+driver.replace('int main(void) {','int main(void) {bool ok=false;\n'+checks+'\n'))
    subprocess.run(['clang','-Iabi','driver.c','libunit.a','-lm','-o','run'],cwd=dir,check=True)
    return subprocess.run([dir/'run'],input=data,timeout=6).returncode
if __name__=='__main__':
    with TemporaryDirectory() as d:
        sys.exit(run(sys.argv[1],Path(d)))
