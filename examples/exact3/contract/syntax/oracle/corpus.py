"""Replay every public raw/token vector under laser test, in bounded shards."""
import concurrent.futures
import os
import hashlib
import platform
from pathlib import Path
import re
import struct
import subprocess

module = Path('syntax.lsrk').read_bytes()
driver = Path(__file__).with_name('replay.lsrk').read_text()
data = Path('cases.bin').read_bytes()

def shards():
    # Keep similarly sized cases together to avoid allocating a giant
    # FixedArray per two-byte input in the interpreter.
    cases = []
    pos = 0
    while pos < len(data):
        size,_,_,_,n,t,e,b = struct.unpack_from('<8I',data,pos)
        width = 32+size+n*20+t*40+e*28+b
        source = data[pos+32:pos+32+size]
        depth = 1+sum(source.count(ch) for ch in b'\n([{\x60$')
        budgets = (5*n, depth, 11*max(t,4*n+3 if e else 0), max(b,size+8192 if e else 0))
        cases.append((width,pos,budgets))
        pos += width
    assert pos==len(data)
    cases.sort(reverse=True)
    group = []
    total = 0
    for row in cases:
        if total+row[0]>1_800_000:
            yield group
            group = []
            total = 0
        group.append(row)
        total += row[0]
    if group:
        yield group

def render(group):
    body = driver
    for var,cap in zip(('raw','stack','tokens','text'),map(max,zip(*(c[2] for c in group)))):
        body,k = re.subn(r'(var '+var+r': FixedArray\[u\d+, )\d+',lambda m:m[1]+str(max(1,cap)),body)
        assert k==1
    code = bytearray(module)
    code.extend(body.encode())
    batch = bytearray()
    count = 0
    def emit():
        nonlocal count
        code.extend(f'const CS_GROUP_{count}: Slice[u8]=b"'.encode())
        code.extend(b''.join(hexes[b] for b in batch))
        code.extend(f'"\npub fn test_cs_group_{count}() -> bool:\n  return cs_replay(CS_GROUP_{count})\n'.encode())
        count += 1
        batch.clear()
    for width,pos,_ in group:
        if batch and len(batch)+width>32000:
            emit()
        batch.extend(struct.pack('<I',width))
        batch.extend(data[pos:pos+width])
    if batch:
        emit()
    return code,count

def run(item):
    index,group = item
    name = Path(f'corpus_{index:03d}.lsrk')
    code,tests = render(group)
    # Optional local reuse for overlapping coordinator merge cycles.
    # A clean checkout still runs every test by default. Keep the actual
    # parity output and bind it to the full generated program and pin.
    saved = None
    if os.environ.get("CS_SHARD_CACHE"):
        key = hashlib.sha256(Path("compiler-pin").read_bytes()+platform.platform().encode())
        key.update(name.name.encode())
        key.update(code)
        saved = Path(os.environ["CS_SHARD_CACHE"])/key.hexdigest()
        saved.parent.mkdir(parents=True,exist_ok=True)
        # Identical cycles may reach a shard before its first run finishes.
        # Test the cache only under the per-program lock. A crashed writer
        # leaves no successful log and the next process runs the same case.
        import fcntl
        with saved.with_suffix(".lock").open("a") as lock:
            fcntl.flock(lock,fcntl.LOCK_EX)
            return replay(name,group,code,tests,saved)
    return replay(name,group,code,tests,None)

def replay(name,group,code,tests,saved):
    if saved is not None and saved.is_file():
        log = saved.read_text()
        m = re.search(r': (\d+)/(\d+) passed',log)
        if m and m[1]==m[2] and int(m[1])>=tests and 'FAIL' not in log:
            name.with_suffix('.log').write_text(log)
            print(name,len(group),'vectors',tests,'replay batches',m[1],'checks (cached)',flush=True)
            return True
    name.write_bytes(code)
    del code
    result = subprocess.run([os.environ['LASER'],'test',str(name)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log = result.stdout.decode()
    name.with_suffix('.log').write_text(log)
    m = re.search(r': (\d+)/(\d+) passed',log)
    if result.returncode or not m or int(m[1])!=int(m[2]) or int(m[1])<tests:
        print(name, 'FAILED',log[-550:],flush=True)
        return False
    if saved is not None:
        tmp = saved.with_suffix(f'.{os.getpid()}.tmp')
        tmp.write_text(log)
        tmp.replace(saved)
    print(name,len(group),'vectors',tests,'replay batches',m[1],'checks',flush=True)
    name.unlink()
    return True

hexes = [f'\\x{i:02x}'.encode() for i in range(256)]
groups = list(shards())
print(len(groups),'shards for',sum(map(len,groups)),'vectors',flush=True)
jobs = int(os.environ.get("CS_SHARD_JOBS", "3"))
if not 1<=jobs<=3:
    raise SystemExit("CS_SHARD_JOBS must be 1, 2 or 3")
with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
    items=list(enumerate(groups))
    if os.environ.get("CS_SHARD_REVERSE")=="1":
        items.reverse()
    passed = list(pool.map(run,items))
assert all(passed)
