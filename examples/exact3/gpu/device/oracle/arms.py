"""Generate and execute bounded batches under laser test. Keep failures visible."""
import hashlib,json,os,subprocess,sys
from pathlib import Path
from shard import split,test,s
validation=sys.argv[1]=='validation'
kind='validation' if validation else 'wire'
files='types lifecycle schema wire'.split()
if validation:
    files+=Path('validation.order').read_text().split()
body='\n'.join(Path(x+'.lsrk').read_text() for x in files)
replay=Path('oracle/replay.lsrk').read_text()
if validation:
    body+=Path('oracle/validate_replay.lsrk').read_text()
    replay=replay.replace('if k<3:', 'if k==3: return gd_replay_table(edit w: w, edit buf: buf, src: src, want: want)\n\tif k<3:')
body+=replay
directory=s/kind
directory.mkdir(exist_ok=True)
# Build one test function per bounded chunk. Large cases also run via
# native and Wasm exports with a larger loan.
def packs():
    group=[]
    size=0
    for i,(k,b) in enumerate(split()):
        if (k==3)!=validation:continue
        if size+len(b)>24000 and group:
            yield group
            group=[]
            size=0
        group.append((i,b))
        size+=len(b)
    if group:yield group
def run(batch):
    n=batch[0][0][0]
    src=body
    for g in batch:
        data=b''.join(b for i,b in g)
        fn=test(g[0][0],data)
        if max(len(b) for _,b in g)>4000:
            fn=fn.replace('16384','500000').replace('4096','350000')
        src+=fn
    key=hashlib.sha256((Path(os.environ['KPORT']+'/compiler-pin').read_text()+src).encode()).hexdigest()
    log=directory/(key+'.log')
    file=directory/'arm.lsrk'
    if not log.exists():
        file.write_text(src)
        result=subprocess.run([os.environ['LASER'],'test',file,'--target=native64'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(kind,n,len(batch),result.returncode,result.stdout[:320],flush=True)
        if result.returncode:
            (directory/f'failure{n}.txt').write_text(result.stdout)
            if len(batch)>1:
                return sum(run([g]) for g in batch)
            if len(batch[0])>1:
                g=batch[0];j=len(g)//2
                return run([g[:j]])+run([g[j:]])
            failures.append(n)
            return 0
        assert f'{len(batch)}/{len(batch)} passed' in result.stdout
        log.write_text(result.stdout)
    return sum(len(g) for g in batch)
failures=[]
groups=list(packs())
total=0
for i in range(0,len(groups),8):
    total+=run(groups[i:i+8])
    (s/(kind+'.json')).write_text(json.dumps(dict(passed=total,failed=failures)))
print(kind,total,failures)
