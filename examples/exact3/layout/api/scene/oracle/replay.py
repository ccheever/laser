import struct
from collections import Counter

def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def load(name, data):
    init=f"\tvar {name}: FixedArray[u64, {max(1,len(data))}]=fixed_new()\n"
    data=list(data)
    # Lossless arithmetic runs keep the 4,097-child fixture small.
    if len(data)>20000 and name in ("rows","edges"):
        stride={"rows":26,"edges":3}[name]
        for col in range(stride):
            i=col
            while i+stride<len(data):
                diff=data[i+stride]-data[i]
                end=i+stride
                while end<len(data) and data[end]-data[end-stride]==diff:
                    end+=stride
                n=(end-i)//stride
                if n>15 and diff>=0:
                    if data[i] or diff:
                        init+=f"\tfor j in 0..<{n}:\n\t\t{name}[{i}+j*{stride}]=(as_u64(j)*%{diff})+{data[i]}\n"
                    data[i:end:stride]=[0]*n
                i=end
    sparse=b"".join(struct.pack("<IQ",i,x) for i,x in enumerate(data) if x)
    return init+f"\tlet _=la_scene_load(edit dst: {name}.as_mut_slice(), src: {literal(sparse)})\n"


def compact(base,root,rows,edges):
    # The scene loan only needs rows reachable from either root. Keep
    # every ID and chunk identity, and adjust directory offsets.
    result=[0]*((max(root,base if base!=4294967295 else 0)+1)*26)
    todo=[root]
    if base!=4294967295: todo.append(base)
    seen=set()
    live=[]
    while todo:
        id=todo.pop()
        if id in seen:continue
        seen.add(id)
        pos=id*26
        row=rows[pos:pos+26]
        p=row[4]>>32
        n=row[4]&0xffffffff
        row[4]=(len(live)<<32)|n
        result[pos:pos+26]=row
        live.extend(edges[p:p+n*3])
        todo.extend(edges[p:p+n*3:3])
    return result,live


def page_words(rows):
    # A bound on the page pool for the fixed-loan replay: 257 plus twice
    # the widest slot array of each row. The elastic replay needs none.
    words=257
    for i in range(len(rows)//26):
        at=rows[i*26]&255
        cap=1
        while cap<=at: cap*=2
        words+=2*cap+1
    return words


def diff(v):
    _,base,root,cost,rows,edges,want=v
    rows,edges=compact(base,root,rows,edges)
    n=2+len(edges)//3
    slots=min(n, 256) if n>8000 else n
    return load("rows",rows)+load("edges",edges)+f"""
	var stack: FixedArray[u64, {4*slots}]=fixed_new()
	var heap: FixedArray[u64, {2*slots}]=fixed_new()
	var meta: FixedArray[u64, {81+16*slots}]=fixed_new()
	var pool: FixedArray[u64, {min(page_words(rows), 262144)}]=fixed_new()
	var pending: FixedArray[u64, {8*slots}]=fixed_new()
	var ops: FixedArray[u64, {88*slots}]=fixed_new()
	var consumed: FixedArray[u64, 1]=fixed_new()
	var state: FixedArray[u64, 22]=fixed_new()
	var buf: FixedArray[u8, {len(want)+1}]=fixed_new()
	let _=la_scene_job(edit s: state.as_mut_slice(), cmd: 0, base: {base}, root: {root})
	for i in 0..<{cost+2}:
		if i!=0: state[12]=1
		state[13]=0
		let done=la_scene_poll(edit s: state.as_mut_slice(), rows: rows.as_slice(), edges: edges.as_slice(), patches: rows.as_slice().take(0), edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit pool: pool.as_mut_slice(), edit pending: pending.as_mut_slice(), edit heap: heap.as_mut_slice(), edit ops: ops.as_mut_slice(), edit consumed: consumed.as_mut_slice())
		if state[16]!=0 or done!=(i=={cost}): return false
		if i>0 and i<={cost} and (state[12]!=0 or state[13]!=1): return false
		if (i==0 or i>{cost}) and state[13]!=0: return false
	let n=as_u32(state[7])*22
	let count=la_layout_receipt_to_bytes(base: {0 if base==4294967295 else base+2**32}, root: {root}, ops: ops.as_slice().take(n), edit dst: buf.as_mut_slice())
	return la_scene_equal_bytes(data: buf.as_slice(), want: {literal(want)}, count:)
"""


# Budgets for the elastic replay. A cold diff charged 64 or more on its
# first poll takes the direct path, so its units are not the stock cost.
WARM=[0, 1, 2, 100, 3, 64, 1, 1000, 0, 5]
COLD=[0, 1, 2, 63, 3, 0, 1, 7, 5]


def elastic(v, small):
    """The tag-1 vector through the elastic protocol, or "" if too large."""
    _,base,root,cost,rows,edges,want=v
    rows,edges=compact(base,root,rows,edges)
    n=2+len(edges)//3
    if n>2000:
        return ""
    cold=base==4294967295
    out=""
    # Alternate vectors pass the operations out through the smallest window
    # a warm visit can fill (six operations), so the drain runs everywhere.
    for direct in ([False, True] if cold else [False]):
        budgets=[4294967295] if direct else (COLD if cold else WARM)
        name="d" if direct else "e"
        cap=132 if small and not direct else 4294967295
        out+=f"""	var {name}s: FixedArray[u64, 28]=fixed_new()
	{name}s[26]={cap}
	var {name}budgets: FixedArray[u64, {len(budgets)}]=fixed_new()
"""+"".join(f"\t{name}budgets[{i}]={b}\n" for i,b in enumerate(budgets) if b)+f"""	var {name}stack: FixedArray[u64, {8*n+8}]=fixed_new()
	var {name}heap: FixedArray[u64, {4*n+8}]=fixed_new()
	var {name}meta: FixedArray[u64, {2*(81+8*(n+2))}]=fixed_new()
	var {name}pool: FixedArray[u64, {min(2*page_words(rows)+2048, 1048576)}]=fixed_new()
	var {name}pending: FixedArray[u64, {16*n+16}]=fixed_new()
	var {name}ops: FixedArray[u64, {176*n+176}]=fixed_new()
	var {name}out: FixedArray[u64, {176*n+176}]=fixed_new()
	var {name}consumed: FixedArray[u64, 1]=fixed_new()
	var {name}buf: FixedArray[u8, {len(want)+1}]=fixed_new()
	let _=la_scene_job(edit s: {name}s.as_mut_slice(), cmd: 0, base: {base}, root: {root})
	let {name}count=la_scene_elastic_trace(edit s: {name}s.as_mut_slice(), rows: rows.as_slice(), edges: edges.as_slice(), budgets: {name}budgets.as_slice(), cost: {cost}, limit: {len(budgets)*(cost+2)+400+n*24}, direct: {"true" if direct else "false"}, edit stack: {name}stack.as_mut_slice(), edit meta: {name}meta.as_mut_slice(), edit pool: {name}pool.as_mut_slice(), edit pending: {name}pending.as_mut_slice(), edit heap: {name}heap.as_mut_slice(), edit ops: {name}ops.as_mut_slice(), edit consumed: {name}consumed.as_mut_slice(), edit taken: {name}out.as_mut_slice())
	if {name}count==LA_SCENE_NONE: return false
	let {name}n=la_layout_receipt_to_bytes(base: {0 if base==4294967295 else base+2**32}, root: {root}, ops: {name}out.as_slice().take({name}count*22), edit dst: {name}buf.as_mut_slice())
	if not la_scene_equal_bytes(data: {name}buf.as_slice(), want: {literal(want)}, count: {name}n): return false
"""
    return load("rows",rows)+load("edges",edges)+out+"\treturn true\n"


def tests(vectors):
    source=""
    counts=Counter()
    for i,v in enumerate(vectors):
        tag=v[0]
        if tag==0:
            _,root,refs,data,expected,want=v
            body=load("refs",refs)+load("data",data)+load("expected",expected)+f"""
	var stack: FixedArray[u64, {max(1,len(refs)//7)}]=fixed_new()
	var mapped: FixedArray[u64, {max(1,len(refs)//7)}]=fixed_new()
	var table: FixedArray[u64, {6+10*(len(refs)//7)}]=fixed_new()
	var buckets: FixedArray[u64, {max(1,20*(len(refs)//7))}]=fixed_new()
	if not la_scene_tree_trace(root: {root}, refs: refs.as_slice(), edit data: data.as_mut_slice(), want: expected.as_slice(), edit stack: stack.as_mut_slice(), edit mapped: mapped.as_mut_slice(), edit table: table.as_mut_slice(), edit buckets: buckets.as_mut_slice()): return false
	var buf: FixedArray[u8, {len(want)+1}]=fixed_new()
	let count=la_canonical_tree_to_bytes(data: expected.as_slice(), edit dst: buf.as_mut_slice())
	return la_scene_equal_bytes(data: buf.as_slice(), want: {literal(want)}, count:)
"""
        elif tag==1:
            body=diff(v)
            trace=elastic(v, counts[9]%2==0)
            if trace:
                source+=f"\npub fn test_la_scene_elastic_{counts[9]}() -> bool:\n\tfacets fuel\n"+trace
                counts[9]+=1
        elif tag==2:
            _,words,want=v
            body=load("data",words)+f"""
	var buf: FixedArray[u8, {len(want)+1}]=fixed_new()
	let count=la_line_record_encode_into(data: data.as_slice(), edit dst: buf.as_mut_slice())
	return la_scene_equal_bytes(data: buf.as_slice(), want: {literal(want)}, count:)
"""
        elif tag==3:
            if counts[tag]:continue
            spaces=[x for x in vectors if x[0]==3]
            body=load("data",[w for x in spaces for w in x[1]])+load("want",[x[2] for x in spaces])
            body+="\treturn la_scene_space_trace(rows: data.as_slice(), want: want.as_slice())\n"
        elif tag in (5,6):
            if tag==5:
                _,root,rows,edges,want=v
                x=y=0
            else:
                _,root,x,y,rows,edges,want=v
            n=1+len(edges)//3
            body=load("rows",rows)+load("edges",edges)+load("want",want)+f"""
	var stack: FixedArray[u64, {5*n}]=fixed_new()
	var map: FixedArray[u64, {2*n}]=fixed_new()
	var records: FixedArray[u64, {22*n}]=fixed_new()
	var positions: FixedArray[u64, {3*n}]=fixed_new()
	return la_scene_walk_trace(rows: rows.as_slice(), edges: edges.as_slice().take({len(edges)}), root: {root}, x: {x%2**64}, y: {y%2**64}, want: want.as_slice().take({len(want)}), absolute: {"true" if tag==6 else "false"}, edit stack: stack.as_mut_slice(), edit map: map.as_mut_slice(), edit records: records.as_mut_slice(), edit positions: positions.as_mut_slice())
"""
        elif tag==7:
            _,scene,base,new,before,ops,status,root,after=v
            m=len(before)//22
            k=len(ops)//22
            body=load("ops",ops)+load("want",after)+f"""
	var records: FixedArray[u64, {max(1,22*(m+k))}]=fixed_new()
	var map: FixedArray[u64, {max(1,2*(m+k))}]=fixed_new()
	var state: FixedArray[u64, 4]=fixed_new()
	state[0]={scene}
	state[1]={base}
	state[2]={new|4294967296}
	state[3]={m}
"""
            body+="\tlet _=la_scene_load(edit dst: records.as_mut_slice(), src: "+literal(b"".join(struct.pack("<IQ",i,x) for i,x in enumerate(before) if x))+")\n"
            body+=f"""	let status=la_apply_receipt(edit state: state.as_mut_slice(), edit records: records.as_mut_slice(), edit map: map.as_mut_slice(), ops: ops.as_slice().take({len(ops)}))
	if status!={status} or state[0]!={root} or state[3]!={len(after)//22}: return false
	return la_scene_apply_trace(records: records.as_slice(), count: {len(after)//22}, want: want.as_slice().take({len(after)}))
"""
        elif tag==8:
            _,row,want=v
            body=load("row",row)+load("want",want)+"""
	var g: FixedArray[u64, 15]=fixed_new()
	for i in 0..<15:
		g[i]=12345
	if not la_scene_geometry(row: row.as_slice(), edit result: g.as_mut_slice()): return false
	for i in 0..<15:
		if g[i]!=want[i]: return false
	return true
"""
        elif tag==4:
            body=load("published",v[1])+load("edges",v[2])+"\treturn la_scene_publication_trace(published: published.as_slice(), edges: edges.as_slice())\n"
        counts[tag]+=1
        source+=f"\npub fn test_la_scene_trace_{i}() -> bool:\n\tfacets fuel\n"+body
    return source,counts


def root_tests(rows):
    tests=""
    for i,row in enumerate(rows):
        a,x,b,y,env,p,u,q,v=row.split()
        tests+=f"""
pub fn test_la_scene_root_{i}() -> bool:
	let r=la_constraint_space_root(available: LaOffer(first: LaAvailable(tag: {a}, raw: {x}), second: LaAvailable(tag: {b}, raw: {y})), env: {env})
	let basis=r.percent_basis
	return r.env=={env} and basis.first.present=={p} and basis.first.raw=={u} and basis.second.present=={q} and basis.second.raw=={v}
"""
    return tests
