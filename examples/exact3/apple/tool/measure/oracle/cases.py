import struct

def b(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def case(row):
    op,*a=row
    if op=="schedule": return f"return at_schedule({a[0]})=={a[1]}"
    if op=="mark": return f"return at_measure_mark(start: {a[0]},target: {a[1]},ms: {a[2]})=={a[3]}"
    if op=="slow": return f"return at_not_slower(median: {a[0]},spread: {a[1]})=={str(a[2]).lower()}"
    if op=="admit":
        i,r,arm,ask,ans,prod,s,t,v=a
        return f"return at_measure_admit(index: {i},round: {r},arm: {arm},asked: {b(ask)},answer: {b(ans)},product: {b(prod)},start: {s},before: {t})=={v}"
    if op=="short":
        return f"""var times: FixedArray[u64,22]=fixed_new()
var dst: FixedArray[u64,36]=fixed_new()
return at_statistics(times: times.as_slice().take({a[0]}),edit dst: dst.as_mut_slice())=={str(a[1]).lower()}"""
    if op=="stats":
        data=b(struct.pack("<58Q",*a[0],*a[1]))
        return f"""let row={data}
var times: FixedArray[u64,22]=fixed_new()
var dst: FixedArray[u64,36]=fixed_new()
for j in 0..<22: times[j]=row.read_u64_le(8*j)
if not at_statistics(times: times.as_slice(),edit dst: dst.as_mut_slice()): return false
for j in 0..<36:
	if dst[j]!=row.read_u64_le(176+8*j): return false
return true"""
    if op=="id":
        v=b(a[0])
        return f"return at_measure_identifier({v})=={str(a[1]).lower()} and at_measure_bundle({v})=={str(a[2]).lower()} and at_measure_command({v})=={a[3]}"
    if op=="console":
        line,asked,code,w,prod=a
        body=f"""var dst: FixedArray[u64,4]=fixed_new()
var scratch: FixedArray[u8,{len(line.encode())}]=fixed_new()
let code=at_measure_console(line: {b(line)},asked: {b(asked)},edit scratch: scratch.as_mut_slice(),edit dst: dst.as_mut_slice())
"""
        if code!=7: return body+f"return code=={code}"
        return body+f"return code==7 and dst[0]=={w[0]} and dst[1]=={w[1]} and dst[2]=={w[2]} and dst[3]=={len(prod.encode())} and scratch.as_slice().eq_at(0,{b(prod)})"
    raise ValueError(op)
