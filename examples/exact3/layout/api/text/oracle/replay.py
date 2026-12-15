def records(d,i,literal,words):
    data=d['data']
    length=max(1,len(data))
    init=f'var data: FixedArray[u32, {length}]=fixed_new()\n'
    if d["n"]==3:
        g=[1,0,0,1073741824,0,0,0,1,0,0]
        r=[32,0,1,0,0,0]
        a=[0,0,0,1,0,0,0,0]
        assert data==[0]*16+[1000,0,0]+g*1000+[0]*17+[300,300]+r*300+a*300+[0]*19
        init+="""\tdata[16]=1000
	data[10036]=300
	data[10037]=300
	for i in 0..<1000:
		let at=19+i*10
		data[at]=1
		data[at+3]=1073741824
		data[at+7]=1
	for j in 0..<300:
		data[10038+j*6]=32
		data[10040+j*6]=1
		data[11841+j*8]=1
"""
    elif length>1000:
        n=data[16]
        assert data==[0]*16+[n,0,0]+[v for k in range(n) for v in [k,0,0,1065353216,0,0,0,1,0,0]]
        init+=f'''\tdata[16]={n}
\tfor j in 0..<{n}:
\t\tlet at=19+j*10
\t\tdata[at]=j
\t\tdata[at+3]=1065353216
\t\tdata[at+7]=1
'''
    else:
        init+=''.join(f'\tdata[{j}]={x}\n' for j,x in enumerate(data) if x)
    args=f'data: data.as_slice(), n: {d["n"]}'
    if not data:
        init+='\tlet all=data.as_slice()\n'
        args='data: all.take(0), n: 0'
    steps=literal(b''.join(x.to_bytes(8,'little') for x in d["steps"]))
    return f'''
pub fn test_la_text_hash_{i}() -> bool:
	{init}	if not la_text_canonical(data: data.as_slice(), bytes: {literal(d['bytes'])}): return false
	return la_text_steps({args}, steps: {steps}, hash: {d["hash"]})

pub fn test_la_text_poll_{i}() -> bool:
	{init}	var store: FixedArray[u32, {length*2+32}]=fixed_new()
	return la_text_poll_trace(edit store: store.as_mut_slice(), {args}, units: {d["units"]}, hash: {d["hash"]}, trace: {words(d["trace"])}, drains: {d["drains"]})
'''
