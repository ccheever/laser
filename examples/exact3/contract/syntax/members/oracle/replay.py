"""Render tests from the committed answers. The full run includes every projection."""
from pathlib import Path
import gzip,struct,sys

def literal(h):
    return 'b"' + ''.join('\\x'+h[i:i+2] for i in range(0,len(h),2)) + '"'

def ints(s):
    return list(map(int,s.split(','))) if s else []

def words(*xs):
    return struct.pack(f'<{len(xs)}I',*xs)

def view(roots,ns,attrs,text,result):
    n,a,m=map(ints,(ns,attrs,result))
    keep=bytearray([1]*(len(a)//3))
    for i in m[1::4]:keep[i]=0
    return words(int(roots),len(n),len(a),len(m),*n,*a,*m)+keep+bytes.fromhex(text)

def row(t,tag,fields):
    a=ints(fields)
    return words(int(t),int(tag))+struct.pack(f'<{len(a)}Q',*a)

def line(s):
    print("  "+s)

def array(k,data):
    line(f"var {k}: FixedArray[u32, {max(1,len(data))}]=fixed_new()")
    for i,x in enumerate(data):line(f"{k}[{i}]={x}")
    line(f"let {k}s={k}.as_slice()")
    return f"{k}s.take({len(data)})"

def check(expr):
    line(f"if not ({expr}): return false")

def lists(op,a):
    if op=="after":
        ends,cuts=map(ints,a)
        ranges=array("ranges",[v for pair in zip([0]+ends,ends) for v in pair])
        line("var dst: FixedArray[u32, 8]=fixed_new()")
        check(f"cs_splice_after(ranges: {ranges}, edit at: dst.as_mut_slice())")
        result=cuts
    elif op=="names":
        ids,ends,result=map(ints,a)
        p,q=array("ids",ids),array("ends",ends)
        line(f"var dst: FixedArray[u32, {max(1,len(result))}]=fixed_new()")
        check(f"cs_members_declared(ends: {q}, ids: {p}, edit dst: dst.as_mut_slice())=={len(result)//2}")
    else:
        h,he,cut,b,be,result,ends=map(ints,a)
        args=", ".join(f"{k}: {array(k,x)}" for k,x in zip(["host","host_ends","at","block","block_ends"],[h,he,cut,b,be]))
        line(f"var dst: FixedArray[u32, {len(result)}]=fixed_new()")
        line("var sizes: FixedArray[u32, 8]=fixed_new()")
        check(f"cs_splice({args}, edit dst: dst.as_mut_slice(), edit ends: sizes.as_mut_slice())")
        for i,x in enumerate(ends):check(f"sizes[{i}]=={x}")
    for i,x in enumerate(result):check(f"dst[{i}]=={x}")
    line("return true")

def call(op,a):
    x=literal(a[0])
    if op=="declared":
        ends=array("ends",ints(a[2]))
        return f"cs_anatomy_declared(name: {x}, text: {literal(a[1])}, ends: {ends}"
    if op=="line":
        return f"cs_failure_line(step: {a[0]}, text: {literal(a[1])}, kind: {a[2]}, counted: {a[3]}, times: {a[4]}"
    if op=="form":
        first=literal(a[2] if a[2]!='-' else '')
        return f"cs_method_form(name: {x}, count: {a[1]}, ident: {str(a[2]!='-').lower()}, first: {first}"
    if op=="arg":return f"cs_argument(name: {x}, i: {a[1]}"
    if op=="word":return f"cs_failure_word(call: {str(a[0]=='CallFailure').lower()}, tag: {a[1]}"
    if op=="tool":return f"cs_tool_derive(tool: {x}, clause: {literal(a[1])}"
    if op=="number":return f'cs_param_text(number: true, bits: {a[0]}, text: b""'
    if op=="string":return f"cs_param_text(number: false, bits: 0, text: {x}"
    return dict(constant="cs_member_constant(id: "+a[0],kind="cs_step_kind(tag: "+a[0],
                consequence="cs_consequence_word(tag: "+a[0],written="cs_anatomy_written(name: "+x,
                method_fix="cs_method_fix(name: "+x,refusal="cs_refusal(name: "+x)[op]

def test(op,a):
    if op in ("after","splice","names"):return lists(op,a)
    result=a.pop()
    if op=="lookup":
        ends=ints(a[2])
        pairs=array("pairs",[v for i,(s,e) in enumerate(zip([0]+ends,ends)) for v in (s,e,i)])
        args=f"name: {literal(a[0])}, text: {literal(a[1])}, pairs: {pairs}"
        line(f"return cs_param_attr({args})=={a[3]} and cs_sequence_option({args})=={result}")
    elif op=="empty":line(f"return cs_anatomy_is_empty(parts: {a[0]}, marks: {a[1]})=={result}")
    elif op=="named":line(f"return cs_failure_named(call: {str(a[0]=='CallFailure').lower()}, word: {literal(a[1])})=={result}")
    else:
        fn=call(op,a)
        n=len(result)//2
        line(f"var buf: FixedArray[u8, {max(1,n) if result!='-' else 640}]=fixed_new()")
        line(f"let n={fn}, edit dst: buf.as_mut_slice())")
        if result=="-":line("return n==CS_NONE")
        else:line(f"return n=={n} and buf.as_slice().eq_at(0, {literal(result)})")

batches={"view":[],"row":[],"is_method":[]}
for i,s in enumerate(gzip.decompress(Path(__file__).with_name("vectors.tsv.gz").read_bytes()).decode().splitlines()):
    op,*a=s.split('\t')
    if op in batches:
        if op=="is_method":batches[op].append(f"cs_is_method({literal(a[0])})=={a[1]}")
        else:
            b=(view if op=="view" else row)(*a)
            batches[op].append(words(len(b))+b)
    else:
        print(f"pub fn test_cs_mem_{op}_{i}() -> bool:")
        test(op,a)
for op,items in batches.items():
    for i in range(0,len(items),24):
        print(f"pub fn test_cs_mem_{op}_{i}() -> bool:")
        group=items[i:i+24]
        if op=="is_method":
            for s in group:check(s)
            line("return true")
        else:
            line(f"return cs_mem_cases(blob: {literal(b''.join(group).hex())}, views: {str(op=='view').lower()})")
