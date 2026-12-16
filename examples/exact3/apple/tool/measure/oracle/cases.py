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
return at_measure_trace(times: times.as_slice(),expected: dst.as_slice())"""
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
    if op=="align":
        f,n,step,ok,rounded=a
        return f"return at_measure_aligned(field: {f},ceiling: {n})=={str(ok).lower()} and at_measure_page(field: {f},bytes: {n})=={step} and at_measure_round(bytes: {n},step: {step})=={rounded}"
    if op=="size":
        f,n,c,status,v=a
        return f"""var next: FixedArray[u64,1]=fixed_new()
return at_ratchets_check_product(field: {f},now: {n},ceiling: {c},edit next: next.as_mut_slice())=={status} and next[0]=={v}"""
    if op=="debt":
        p,i,o,m,t,v=a
        return f"""var mag: FixedArray[u64,1]=fixed_new()
return at_measure_debt(present: {str(p).lower()},interim: {str(i).lower()},owed: {o},measured: {m},edit magnitude: mag.as_mut_slice())=={t} and mag[0]=={v}"""
    if op in ("scope","lines"):
        return f"return at_measure_{op}({b(a[0])})=={a[1]}"
    if op=="check":
        return f"return at_ratchets_check(failures: {a[0]},applier: {a[1]},swift: {a[2]},applier_limit: {a[3]},swift_limit: {a[4]})=={a[5]}"
    if op=="row":
        s,after,app,row,code,expected=a
        lo=hi=0
        if code in (1,2):
            start=expected.index(row)
            lo=start-(2 if code==2 else 0)
            hi=len(s)-(len(expected)-start-len(row))
            assert expected==s[:lo]+("\n\n" if code==2 else "")+row+s[hi:]
        check=f"return tag=={code} and span[0]=={lo} and span[1]=={hi}"
        if code<3:
            check=f"""if tag!={code} or span[0]!={lo} or span[1]!={hi}: return false
var dst: FixedArray[u8,{len(expected)}]=fixed_new()
let n=at_measure_splice(s: {b(s)},row: {b(row)},mode: tag,start: span[0],end: span[1],edit dst: dst.as_mut_slice())
if n!={len(expected)} or not dst.as_slice().eq_at(0,{b(expected)}): return false
return at_measure_write(valid: true,old: {b(s)},revised: dst.as_slice())=={str(expected!=s).lower()}"""
        return f"""var old: FixedArray[u32,{16*(len(s)+2)}]=fixed_new()
var fresh: FixedArray[u32,{16*(len(row)+2)}]=fixed_new()
var text: FixedArray[u8,{len(s)}]=fixed_new()
var keys: FixedArray[u8,{len(row)}]=fixed_new()
var span: FixedArray[u32,2]=fixed_new()
let tag=at_measure_record_device_product(s: {b(s)},after: {b(after)},app: {b(app)},row: {b(row)},edit old: old.as_mut_slice(),edit old_keys: text.as_mut_slice(),edit fresh: fresh.as_mut_slice(),edit new_keys: keys.as_mut_slice(),edit span: span.as_mut_slice())
{check}"""
    if op in ("name","template"):
        call=f"at_measure_read(index: {a[0]},nonce: {a[1]}," if op=="name" else f"at_measure_template(tag: {a[0]},"
        return f"""var dst: FixedArray[u8,128]=fixed_new()
let n={call}edit dst: dst.as_mut_slice())
return n=={len(a[-1])} and dst.as_slice().eq_at(0,{b(a[-1])})"""
    if op=="end":
        return f"return at_measure_end(first_error: 0,count: {a[0]},status: {a[1]},whole: {str(a[2]).lower()})=={a[3]}"
    if op in ("config","limits","interim"):
        s=a[0]
        n=len(s.encode())
        prefix=f"""var e: FixedArray[u32,{16*min(n+2,128)}]=fixed_new()
var text: FixedArray[u8,{max(1,n)}]=fixed_new()
"""
        if op=="limits":
            expected=bytes(a[2])
            return prefix+f"""var buf: FixedArray[u8,{len(expected)}]=fixed_new()
let k=at_measure_limits(s: {b(s)},edit events: e.as_mut_slice(),edit text: text.as_mut_slice(),edit dst: buf.as_mut_slice())
"""+("return k== -4294967298" if a[1] else f"return k=={len(expected)} and buf.as_slice().eq_at(0,{b(expected)})")
        args=f"s: {b(s)},edit e: e.as_mut_slice(),edit text: text.as_mut_slice()"
        if op=="interim":
            return prefix+f"return at_measure_interim({args})=={a[1]}"
        return prefix+f"""var dst: FixedArray[u64,4]=fixed_new()
let k=at_measure_config({args},edit dst: dst.as_mut_slice())
"""+("return k==1" if a[1] is None else "return k==0"+"".join(f" and dst[{j}]=={v}" for j,v in enumerate(a[1])))
    if op=="output":
        app,data,exe,bundle,row=a
        return f"""var dst: FixedArray[u8,{len(row)}]=fixed_new()
let n=at_measure_row(app: {b(app)},ledger: {b(bytes(data))},executable: {exe},bundle: {bundle},edit dst: dst.as_mut_slice())
return n=={len(row)} and dst.as_slice().eq_at(0,{b(row)})"""
    if op=="text":
        n=len(a[1].encode())
        return f"""var dst: FixedArray[u8,{n}]=fixed_new()
if at_measure_text(which: {a[0]},edit dst: dst.as_mut_slice().take_mut({n-1}))!= -{n}: return false
let size=at_measure_text(which: {a[0]},edit dst: dst.as_mut_slice())
return size=={n} and dst.as_slice().eq_at(0,{b(a[1])})"""
    raise ValueError(op)
