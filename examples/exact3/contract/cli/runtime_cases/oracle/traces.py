"""Frame the CLI runner's boot, action, lookup and event inputs."""
from pathlib import Path
import hashlib,struct
from vectors import decode,literal
import json

def generate(work):
    checks=[Path(__file__).with_name('trace.in').read_text()]
    extra=[]
    counts={}
    def test(name,expr):
        counts[name]=counts.get(name,0)+1
        checks.append(f'pub fn test_cli_{name}_{len(checks)}() -> bool:\n  return {expr}\n')
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        root=work/group
        rows=list(decode((root/f'calls{index}.bin').read_bytes(),(root/f'answers{index}.bin').read_bytes()))
        plans={hashlib.sha256(b).digest():b for _,_,op,b,_ in rows if op in [0,1,35] and b}
        devices=[b for _,_,op,b,_ in rows if op==45 and b]
        trace=bytearray()
        for line in (root/f'{index}.log').read_text().splitlines():
            key,*args=line.split('\t')
            data=b''
            ident=0
            if key=='boot':
                op=0
                session,x,y,font,raw=args
                ident=int(session)
                data=struct.pack('<III',int(x),int(y),int(font))
                extra.append(f'pub fn test_cli_boot_{len(extra)}() -> bool:\n\treturn cli_verify_plan(data: {literal(bytes.fromhex(raw))},entry: b"")\n')
            elif key=='lookup':
                op=2
                data=bytes.fromhex(args[0])
            elif key=='node':
                op=3
                ident=int(args[0])
            elif key=='event':
                op=4
                ident=int(args[0])
                data=bytes.fromhex(args[1])
            elif key=='action':
                op={'boot_internal':1,'act':5,'derive':6,'slot':7}[args[0]]
                data=bytes.fromhex(args[1])
            elif key=='selection':
                table=bytes.fromhex(args[0])
                plan=plans[table[4:36]]
                test('selection',f'cli_selection(plan: {literal(plan)},table: {literal(table)})')
                continue
            elif key=='digest':
                raw=devices.pop(0)
                test('driver',f'cli_sha(data: {literal(raw)},expected: {literal(bytes.fromhex(args[0]))}) and base_accept(s: {literal(raw)})')
                continue
            else:continue
            trace.extend(struct.pack('<BII',op,ident,len(data))+data)
        assert not devices
        if trace:test('support',f'cli_trace(data: {literal(trace)})')
    print(counts,len(extra),'runner starts')
    (work/'trace_test.lsrk').write_text('\n'.join(checks))
    (work/'trace.sha256').write_text(hashlib.sha256(''.join(checks+extra).encode()).hexdigest()+'\n')
    return extra
