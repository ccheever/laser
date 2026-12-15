"""Partition the corpus at frame boundaries for Pilot's per-test fuel."""
import os
from pathlib import Path
import subprocess, sys, json
s=Path(os.environ['S'])
def frames(path):
    raw=path.read_bytes()
    i=0
    while i<len(raw):
        p=i
        parts=2 if raw[i]==0 else 8
        i+=1
        for _ in range(parts):
            i+=2+int.from_bytes(raw[i:i+2],'little')
        assert i<=len(raw)
        yield raw[p:i]
def batches():
    batch=[]
    size=0
    for path in sorted((s/'vectors').iterdir()):
        for f in frames(path):
            if size+len(f)>2400000:
                yield batch
                batch=[]
                size=0
            batch.append(f)
            size+=len(f)
    if batch: yield batch
esc=[f'\\x{x:02x}' for x in range(256)]
def source(batch):
    part=bytearray()
    for f in batch:
        if len(part)+len(f)>10000:
            yield ''.join(map(esc.__getitem__,part))
            part.clear()
        part.extend(f)
    if part: yield ''.join(map(esc.__getitem__,part))
def run(index,batch):
    path=s/f'batch{index}.lsrk'
    with path.open('w') as out:
        out.write((s/'op.lsrk').read_text())
        for i,b in enumerate(source(batch)):
            print(f'pub fn test_op_chunk_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn op_frames(src: b"{b}")',file=out)
    result=subprocess.run([os.environ['LASER'],'test',str(path),'--json'],text=True,capture_output=True)
    print(index,len(batch),result.stdout[:500],result.stderr[:500],flush=True)
    result.check_returncode()
    path.unlink()
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor
    from collections import deque
    jobs=int(os.environ.get("OP_JOBS", "2"))
    work=deque()
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        for i,b in enumerate(batches()):
            work.append(pool.submit(run,i,b))
            if len(work)>=jobs: work.popleft().result()
            if len(sys.argv)>1 and i+1>=int(sys.argv[1]): break
        for job in work: job.result()
