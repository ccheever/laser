from pathlib import Path
import struct, json, subprocess, difflib, sys

def compare(work,cases,short=True):
    data=bytearray()
    checks=[]
    for label,mode,p,ok,expected in cases:
        result=bytes([1-ok])+expected.encode()
        for size in ([len(result),len(result)-1] if short else [len(result)]):
            data.extend(struct.pack('<III',mode,len(p),size))
            data.extend(p)
            checks.append((label,mode,size,result if size==len(result) else None))
    buf=subprocess.check_output([work/'runner'],input=data)
    pos=0
    failures=[]
    for label,mode,size,expected in checks:
        n,=struct.unpack_from('<q',buf,pos)
        pos+=8
        actual=buf[pos:pos+max(0,n)]
        pos+=len(actual)
        if expected is None and n==-1: continue
        if expected is not None and n==len(expected) and actual==expected: continue
        failures.append(label)
        if len(failures)<5:
            print(label,mode,size,n)
            if expected:
                diff=difflib.unified_diff(expected.decode().splitlines(),actual.decode(errors='replace').splitlines(),n=1)
                print('\n'.join(diff)[:600])
    assert pos==len(buf) and not failures, (len(failures),len(checks))
    return len(checks)

if __name__=='__main__':
    work=Path(sys.argv[1])
    cases=[json.loads(l) for l in (work/'emit/cases.jsonl').read_text().splitlines()]
    print(compare(work,[c for c in cases if c[1]<16 or c[1] in [18,19]]))
