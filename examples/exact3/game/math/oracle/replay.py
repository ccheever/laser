"""Replay every vector word. Limit both the ROM size and per-test Pilot fuel."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import json, os, subprocess, sys
root = Path(__file__).resolve().parents[1]
esc = [f"\\x{i:02x}" for i in range(256)]
def literal(data):
    return 'b"' + ''.join(map(esc.__getitem__, data)) + '"'

def run(name, src):
    path = Path(name+'.lsrk')
    path.write_text(src)
    out = subprocess.check_output([os.environ['LASER'],'test',str(path),'--target=native64','--native-timeout-ms','3600000','--json'])
    report=json.loads(out)
    assert report['ok'] and report['entry_errors']==0
    assert [(e['path'],e['status']) for e in report['entries']]==[(str(path),'complete')]
    if name.startswith('shard'): path.unlink()
    print('replay' if name.startswith('shard') else name, json.dumps({k: report[k] for k in ('ok','passed','failed','arms')}, separators=(',',':')),flush=True)
    return json.loads(out)['passed']

def replay(pool):
    pending = []
    sequence = 0

    def submit(src):
        nonlocal checks, sequence
        if len(pending) >= 2:
            checks += pending.pop(0).result()
        sequence += 1
        pending.append(pool.submit(run, f'shard{sequence}', src))

    sys.path.insert(0,str(root/'tests'))
    from blocks import advance
    body = Path('suite.lsrk').read_text()
    for name in ('small','pairs','shader','audit'):
        data=Path(name+'.bin').read_bytes()
        body+=f'\npub fn test_gm_fixture_{name}() -> bool:\n\treturn gm_replay_{name}({literal(data)})\n'
    committed=(root/'oracle/fixtures.lsrk').read_text()
    assert body == Path('suite.lsrk').read_text()+committed
    checks=run('fixtures',body)
    body=Path('suite.lsrk').read_text().replace('pub fn test_gm_', 'fn gm_already_checked_')
    for name, edges, count, stride, block, initial, draws in [
            ('norm',1314,1000000,36,2000,0x1932ac57,4),
            ('roots',18,1000000,4,10000,0x71932ac5,1),
            ('mix',0,2000000,4,10000,7,3)]:
        data = Path(name+'.bin').read_bytes()
        assert len(data)==(edges+count)*stride
        tests=[]
        if edges:
            tests.append(f'pub fn test_gm_{name}_edges() -> bool:\n\treturn gm_replay_{name}(want: {literal(data[:edges*stride])}, start: 0, edges: true)\n')
        for base in range(0,count,block):
            at=(edges+base)*stride
            want=literal(data[at:at+block*stride])
            seed=advance(initial,base*draws,name=='mix')
            flag=', edges: false' if edges else ''
            tests.append(f'pub fn test_gm_{name}_{base}() -> bool:\n\treturn gm_replay_{name}(want: {want}, start: {seed}{flag})\n')
            if len(tests)>=32 or base+block==count:
                submit( body+''.join(tests))
                tests=[]
    data=Path('cases.bin').read_bytes()
    assert len(data)==103512*692
    for base in range(0,103512,4096):
        tests=[]
        for j in range(base,min(103512,base+4096),64):
            chunk=literal(data[j*692:(j+64)*692])
            tests.append(f'pub fn test_gm_packet_{j}() -> bool:\n\treturn gm_replay_cases({chunk})\n')
        submit(body+''.join(tests))
    with open('scalars.bin', 'rb') as stream:
        for base in range(0, 1000000, 32768):
            tests=[]
            for j in range(base, min(1000000,base+32768), 256):
                data=stream.read(76*min(256,1000000-j))
                assert len(data)==76*min(256,1000000-j)
                tests.append(f'pub fn test_gm_scalars_{j}() -> bool:\n\treturn gm_replay_scalars({literal(data)})\n')
            submit(body+''.join(tests))
        assert not stream.read(1)
    for task in pending:
        checks += task.result()
    print('All vectors replayed',flush=True)
    Path('replay.count').write_text(str(checks))

if __name__=='__main__':
    with ThreadPoolExecutor(2) as pool:
        replay(pool)
