import json

def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def xctest(row):
    _,root,base,device,test,output,fault,requests,printed,error=row
    swift=next((r.split('\0',2)[2] for r in requests if r.startswith("write\0")), "")
    steps=requests+[printed]
    lines=["var job: FixedArray[u32,2]=fixed_new()", f"var dst: FixedArray[u8,{max(len(s.encode()) for s in steps)}]=fixed_new()"]
    for i,s in enumerate(steps):
        n=len(s.encode())
        code=fault if i==len(requests) else 0
        lines.append(f"if at_fields_xctest(edit job: job.as_mut_slice(), error: {code}, root: {lit(root)}, base: {lit(base)}, test: {lit(test)}, id: {lit(device)}, swift: {lit(swift) if i==3 else 'b'+chr(34)*2}, report: {lit(output)}, edit dst: dst.as_mut_slice())!={n}: return false")
        if n: lines.append(f"if not dst.as_slice().eq_at(0,{lit(s)}): return false")
    lines.append(f"return job[0]==7 and job[1]=={error}")
    return '\n'.join(lines)
