"""Pass Swift compiler inputs through K while retaining the Rust test binaries."""
from pathlib import Path
import json, os, re, shutil, struct, subprocess, sys, tempfile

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

def unique(s,old,new,n):
    # Rust replacen can address two identical anchors. Expand each occurrence
    # with the shortest unique surrounding text before asking K for one match.
    pos=0
    rows=[]
    while n and (at:=s.find(old,pos))!=-1:
        left,right=at,at+len(old)
        while s.count(s[left:right])!=1:
            left=max(0,left-1)
            right=min(len(s),right+1)
        rows.append((s[left:right],s[left:at]+new+s[at+len(old):right]))
        s=s[:at]+new+s[at+len(old):]
        pos=at+len(new)
        n-=1
    return rows

def recover(expected,inputs,changes):
    # Use the original production bytes or a clean input seen earlier in
    # this test. The two double edits are adjacent calls in the Rust source.
    for s in inputs:
        if s==expected or abs(len(s)-len(expected))>2048: continue
        for index,(a,b,n) in enumerate(changes):
            if a not in s: continue
            once=s.replace(a,b,n)
            if once==expected: return s,unique(s,a,b,n)
            if index+1<len(changes):
                c,d,m=changes[index+1]
                if c in once and once.replace(c,d,m)==expected:
                    return s,unique(s,a,b,n)+unique(once,c,d,m)
    return expected,[]

def forward():
    work=Path(os.environ['SEEDS_WORK'])
    real=os.environ['SEEDS_XCRUN']
    args=sys.argv[1:]
    if args[0]=='simctl':
        os.execv(real,[real,'simctl','--set',os.environ['SEEDS_SIM'],*args[1:]])
    if args[0]!='swiftc': os.execv(real,[real,*args])
    trace=work/'wave'
    tree=work/'tree'
    changes=edits(tree)
    original=tree/'apple/swift'
    pool=[p.read_text() for p in (trace/'seen').glob('*')]
    pool.extend(p.read_text() for p in [original/(name+'.swift') for name in (
        'App','Head','Style','Dialogs','Applier','Chrome','ChromeBadge','TextMeasurement','Observation',
        'Accessibility','NativeAppearance')]+[tree/'apple/tabs/TabBarHost.swift'])
    with tempfile.TemporaryDirectory(dir=trace) as d:
        for i,f in enumerate(args):
            if not f.endswith('.swift'): continue
            src=Path(f)
            expected=src.read_bytes().decode()
            before,rows=recover(expected,pool,changes)
            base=Path(d)
            (base/'source').write_bytes(before.encode())
            (base/'registry').write_bytes(frame(rows))
            data=subprocess.check_output([work/'wave_bridge',base/'source',base/'registry'])
            if data!=expected.encode(): raise ValueError(f'K compiler input mismatch {src.name}')
            dest=base/src.name
            dest.write_bytes(data)
            args[i]=str(dest)
            import hashlib
            digest=hashlib.sha256(data).hexdigest()
            (trace/'seen'/digest).write_bytes(data)
            with (trace/'inputs.jsonl').open('a') as log:
                log.write(json.dumps([src.name,digest,rows,hashlib.sha256(before.encode()).hexdigest()])+'\n')
        return subprocess.call([real,*args])

def configure(work,env,sim):
    trace=work/'wave'
    if trace.exists(): shutil.rmtree(trace)
    (trace/'seen').mkdir(parents=True)
    proxy=trace/'xcrun'
    proxy.write_text('#!'+sys.executable+'\n'+Path(__file__).read_text())
    proxy.chmod(0o755)
    env.update(SEEDS_XCRUN=shutil.which('xcrun'),SEEDS_SIM=str(sim),PATH=str(trace)+os.pathsep+env['PATH'],
               CLANG_MODULE_CACHE_PATH=str(work/'clang'),SWIFT_MODULECACHE_PATH=str(work/'swift'))
    subprocess.run(['rustc','--edition=2021','-O','oracle/wave_bridge.rs','-L','native='+str(work),'-l','static=seeds','-o',work/'wave_bridge'],env=env,check=True)
if __name__=='__main__': sys.exit(forward())
