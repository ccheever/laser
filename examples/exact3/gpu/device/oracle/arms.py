"""Generate and execute bounded batches under laser test. Keep failures visible."""
import hashlib,json,os,subprocess,sys
from pathlib import Path
from pack import compress
from shard import split,test,s
validation=sys.argv[1]!='wire'
large=sys.argv[1]=='large'
if large: loans=dict(map(lambda l:map(int,l.split()),(s/'loans').read_text().splitlines()))
from scenes import rows
scenes={i for i,_ in rows()} if validation else set()
kind=sys.argv[1]
files='vendor/base/003/checksum vendor/base/003/radix types lifecycle schema wire'.split()
if validation:
    files+=Path('validation.order').read_text().split()
body='\n'.join(Path(x+'.lsrk').read_text() for x in files)
replay=Path("oracle/replay.lsrk").read_text()
if not validation:replay="".join(line for line in replay.splitlines(keepends=True) if "if k==3" not in line)
if validation:
    body+=Path('oracle/validate_replay.lsrk').read_text()
body+=replay
directory=s/kind
directory.mkdir(exist_ok=True)
# Build one test function per bounded chunk. Large cases also run via
# native and Wasm exports with a larger loan.
def packs():
    group=[]
    size=0
    for i,(k,b) in enumerate(split()):
        if (k in (3,7))!=validation or i in scenes:continue
        if validation and (len(b)>10000)!=large:continue
        if size+len(b)>(64000 if validation else 24000) and group:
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
        data=compress(g) if validation else b''.join(b for i,b in g)
        fn=test(g[0][0],data)
        if validation and not large:
            fn=fn.replace("16384]","8192]").replace("4096]","256]")
        elif max(len(b) for _,b in g)>4000:
            fn=fn.replace('16384]',str(loans[n] if large else 500000)+']').replace('4096','256' if validation else '350000')
        src+=fn
    key=hashlib.sha256((os.environ['K_PIN']+src).encode()).hexdigest()
    log=directory/(key+'.log')
    file=directory/f'arm{os.getpid()}.lsrk'
    if not log.exists():
        file.write_text(src)
        limit=int(os.getenv("LARGE_SECONDS","600")) if large else 0
        timeout=directory/(key+'.timeout')
        if limit and timeout.exists() and int(timeout.read_text())>=limit:
            raise TimeoutError(n)
        try:
            result=subprocess.run([os.environ['LASER'],'test',file,'--target=native64'],
                stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=limit or None)
        except subprocess.TimeoutExpired:
            timeout.write_text(str(limit))
            raise TimeoutError(n)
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
if validation:groups.sort(key=lambda g:max(len(x[1]) for x in g)>4000)
parts=int(os.getenv("PARTS",1))
part=int(os.getenv("PART",0))
groups=groups[part::parts]
if parts>1:kind+=str(part)
total=0
batch_size=1 if large else 8
for i in range(0,len(groups),batch_size):
    try:
        total+=run(groups[i:i+batch_size])
    except TimeoutError as e:
        print("laser test timed out on vector",e,flush=True)
        (s/(kind+'.json')).write_text(json.dumps(dict(passed=total,failed=failures,
            timeout=int(str(e)),seconds=int(os.getenv("LARGE_SECONDS","600")),
            incomplete=[n for g in groups[i:] for n,_ in g])))
        break
    (s/(kind+'.json')).write_text(json.dumps(dict(passed=total,failed=failures)))
print(kind,total,failures)

assert not failures, failures
