"""Truncate and perturb the authored examples at lexical boundaries."""
from pathlib import Path
import random,re,struct
def records(payload):
    while payload:
        size=struct.unpack_from('<I',payload)[0]
        yield payload[16:16+size]
        payload=payload[16+size:]

rng=random.Random(1205)
examples=list(records(Path('cases.bin').read_bytes()))
candidates=set()
for example in examples:
    for m in re.finditer(rb'"[^"]*"|[a-zA-Z0-9_-]+|[^\s]',example):
        p,q=m.span()
        candidates.add(example[:q])
        candidates.add(example[:p]+rng.choice([b"",b"42",b"}",b";",b"/- ",b"true",b"foo",b'"Z"',b"\n"])+example[q:])
candidates.difference_update(examples)
candidates.discard(b'')
print(len(candidates),'prefix and substitution cases')
import json,resource,subprocess,zlib,sys
here=Path(__file__).parent
def pack(rows):
    return b''.join(struct.pack('<4I',len(b),1,1,77)+b for b in rows)
def limits():
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    # Darwin can reject even a lowered RLIMIT_DATA before exec.
    # The per-case timeout below bounds its non-advancing reference.
    if sys.platform.startswith("linux"):
        cap=96*1024**2
        soft,hard=resource.getrlimit(resource.RLIMIT_AS)
        if hard!=resource.RLIM_INFINITY: cap=min(cap,hard)
        resource.setrlimit(resource.RLIMIT_AS,(cap,hard))
def drive(exe,file,seconds):
    return subprocess.run(['./'+exe,file],preexec_fn=limits,capture_output=True,timeout=seconds)

# A fixed, reviewable inventory locks the non-returning Rust inputs.
# Never turn an unexpected failure into a skip on the differential path.
bad=[s.encode() for s in json.loads((here/'nonprogress.json').read_text())]
assert len(set(bad))==len(bad) and set(bad)<=candidates
normal=sorted(candidates-set(bad))
Path('finished.bin').write_bytes(pack(normal))
reference=drive('compare','finished.bin',90)
reference.check_returncode()
assert reference.stdout==zlib.decompress((here/'edges.zlib').read_bytes())
actual=drive('integrated','finished.bin',90)
actual.check_returncode()
assert reference.stdout==actual.stdout
assert len(actual.stdout.splitlines())==len(normal)
print(len(normal),'additional raw answers matched')

# Exercise all known stalls separately with a firm memory and wall limit.
# K must return a diagnostic. No stock answer is asserted for these.
stalls=[]
for case in bad:
    Path('segment.bin').write_bytes(pack([case]))
    try:
        seconds=0.1 if sys.platform=='darwin' and case.startswith(b'decoration') else 1
        p=drive('compare','segment.bin',seconds)
        assert p.returncode!=0 and b'memory allocation of ' in p.stderr,(case,p.returncode)
        stalls.append(p.stderr.splitlines()[0].decode())
    except subprocess.TimeoutExpired:
        stalls.append(f'timeout after {seconds} seconds')
    p=drive('integrated','segment.bin',5)
    p.check_returncode()
    assert b'syntax-expected-newline' in p.stdout,(case,p.stdout[:400])
Path('limits.json').write_text(json.dumps(stalls))
print(len(stalls),'stock stalls, K diagnosed each')
