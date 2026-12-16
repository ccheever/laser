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
    raise ValueError(op)
