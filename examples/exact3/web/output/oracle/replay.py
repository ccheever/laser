from pathlib import Path as P

def literal(x):
    return 'b"'+''.join('\\x'+x[i:i+2] for i in range(0,len(x),2))+'"'

def tests(report):
    rows=P('oracle/vectors').read_text().splitlines()
    report['vectors']=len(rows)
    for i,line in enumerate(rows):
        kind,*args=line.split(' ')
        expected=args.pop()
        prefix=''
        a=literal(args[0])
        if kind=='config':
            prefix="""	var ends: FixedArray[u32,9]=fixed_new()
	var numbers: FixedArray[u64,7]=fixed_new()
	for i in 0..<9:
		ends[i]=i+1
		if i>=3: ends[i]=i+3
	numbers[0]=as_u64(0)-%1
	for i in 1..<7: numbers[i]=as_u64(i)
"""
            call='web_output_config(data: b"dcox\\n\\"tbghl", ends: ends.as_slice(), numbers: numbers.as_slice(), grants: 2, flags: '+args[0]
        elif kind=='document':
            flags,data,ends=args
            words=ends.split(',')
            prefix=f'\tvar idx: FixedArray[u32,{len(words)}]=fixed_new()\n'
            prefix+=''.join(f'\tidx[{j}]={x}\n' for j,x in enumerate(words))
            call=f'web_open_document(data: {literal(data)}, offsets: idx.as_slice(), flags: {flags}, scripts: 8'
        elif kind=='script':call=f'web_covering_script_if(needed: {args[0]}, tabs: {args[1]}'
        elif kind=='css':call=f'web_covering_css(tabs: {args[0]}'
        elif kind=='local':call=f'web_local_delivery_check(script: {a}'
        elif kind=='sha':call=f'web_output_revision(data: {a}'
        elif kind=='fold':call=f'web_output_folded(name: {a}'
        elif kind=='scheme':call=f'web_append_scheme(scheme: {a}'
        elif kind=='sheet':call=f'web_document_sheet(css: {a}'
        elif kind=='html':call=f'web_delivery_attach_prepared(name: {a}, data: {literal(args[1])}'
        else: raise ValueError(kind)
        n=len(expected)//2
        yield f'''pub fn test_web_output_{i}() -> bool:
{prefix}	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	let n={call}, edit dst: dst.as_mut_slice())
	return n=={n} and dst.as_slice().eq_at(0,{literal(expected)})
'''
    yield P('oracle/private.lsrk').read_text()
