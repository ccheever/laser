"""Pass Swift compiler inputs through K while retaining the Rust test binaries."""
from pathlib import Path
import hashlib, lzma, json, os, re, shutil, struct, subprocess, sys, tempfile

def edits(tree):
    # Read the literal replacement arguments, including the table-driven cases.
    string=r'"(?:[^"\\]|\\.)*"'
    seq=r'\s*,\s*'
    pair=f'({string}){seq}({string})'
    result=[]
    for wave in (1,2):
        code=(tree/f'apple/tool/tests/wave{wave}_host_fixes.rs').read_text()
        for a,b,n in re.findall(r'\.replacen?\(\s*'+pair+'(?:'+seq+r'(\d+))?\s*,?\s*\)',code):
            result.append((json.loads(a),json.loads(b),int(n or -1)))
        for block in re.findall(r'for \(from, to, failure\) in \[(.*?)\] \{',code,re.S):
            for a,b in re.findall(r'\(\s*'+pair+seq+string,block):
                result.append((json.loads(a),json.loads(b),-1))
        if wave==1:
            block=code.split('const TAB_SWITCH_SEEDS:')[1].split('];')[0]
            for a,b in re.findall(string+seq+pair+seq+string,block):
                result.append((json.loads(a),json.loads(b),1))
    return result

def word(n): return struct.pack('<I',n)
def text(s):
    b=s.encode()
    return word(len(b))+b

def frame(rows):
    return word(1)+word(0)+word(len(rows))+b''.join(
        text('swift')+word(0)+word(0)+text(a)+text(b) for a,b in rows)

def recording(tree):
    frozen=json.loads(lzma.decompress(Path('oracle/swift.json.xz').read_bytes()))
    calls=json.loads(Path('oracle/wave-calls.json').read_text())
    ops=edits(tree)
    used=[]
    for i,(name,start,rows,end) in enumerate(frozen['observations']):
        actual=frozen['sources'][start]
        refs=calls.get(str(i),[])
        assert bool(refs)==bool(rows)==(start!=end), (i,name)
        for index in refs:
            old,new,limit=ops[index]
            used.append(index)
            assert old in actual, (i,name)
            actual=actual.replace(old,new,limit)
        assert actual==frozen['sources'][end], (i,name)
    assert sorted(used)==list(range(len(ops)))
    return frozen

def forward():
    work=Path(os.environ['SEEDS_WORK'])
    real=os.environ['SEEDS_XCRUN']
    args=sys.argv[1:]
    if args[0]=='simctl':
        os.execv(real,[real,'simctl','--set',os.environ['SEEDS_SIM'],*args[1:]])
    if args[0]!='swiftc': os.execv(real,[real,*args])
    trace=work/'wave'
    plan=json.loads((trace/'plan.json').read_text())
    log=trace/'inputs.jsonl'
    cursor=len(log.read_text().splitlines()) if log.exists() else 0
    with tempfile.TemporaryDirectory(dir=trace) as d:
        for i,f in enumerate(args):
            if not f.endswith('.swift'): continue
            src=Path(f)
            expected=src.read_bytes()
            name,start,rows,end=plan[cursor]
            cursor+=1
            if src.name!=name or hashlib.sha256(expected).hexdigest()!=end:
                raise ValueError(f'unrecorded Swift input {src.name} at {cursor}')
            before=(trace/'original'/start).read_bytes()
            base=Path(d)
            (base/'source').write_bytes(before)
            (base/'registry').write_bytes(frame(rows))
            data=subprocess.check_output([work/'wave_bridge',base/'source',base/'registry'])
            if data!=expected: raise ValueError(f'K compiler input mismatch {src.name}')
            dest=base/src.name
            dest.write_bytes(data)
            args[i]=str(dest)
            digest=hashlib.sha256(data).hexdigest()
            (trace/'seen'/digest).write_bytes(data)
            with (trace/'inputs.jsonl').open('a') as log:
                log.write(json.dumps([src.name,digest,rows,start])+'\n')
        return subprocess.call([real,*args])

def configure(work,env,sim):
    trace=work/'wave'
    if trace.exists(): shutil.rmtree(trace)
    (trace/'seen').mkdir(parents=True)
    frozen=recording(work/'tree')
    (trace/'original').mkdir()
    for digest,src in frozen['sources'].items():
        raw=src.encode()
        assert hashlib.sha256(raw).hexdigest()==digest
        (trace/'original'/digest).write_bytes(raw)
    (trace/'plan.json').write_text(json.dumps(frozen['observations']))
    proxy=trace/'xcrun'
    proxy.write_text('#!'+sys.executable+'\n'+Path(__file__).read_text())
    proxy.chmod(0o755)
    env.update(SEEDS_XCRUN=shutil.which('xcrun'),SEEDS_SIM=str(sim),PATH=str(trace)+os.pathsep+env['PATH'],
               CLANG_MODULE_CACHE_PATH=str(work/'clang'),SWIFT_MODULECACHE_PATH=str(work/'swift'))
    subprocess.run(['rustc','--edition=2021','-O','oracle/wave_bridge.rs','-L','native='+str(work),'-l','static=seeds','-o',work/'wave_bridge'],env=env,check=True)
if __name__=='__main__': sys.exit(forward())
