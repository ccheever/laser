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
    # la_scene_page_words: 257 plus a directory page for each row. It is a
    # bound; the 4,097-child fixture needs far less than its 2.1M words.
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
