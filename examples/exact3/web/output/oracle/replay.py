from pathlib import Path as P

def literal(x):
    return 'b"'+''.join('\\x'+x[i:i+2] for i in range(0,len(x),2))+'"'

def tests(report):
    rows=P('oracle/vectors').read_text().splitlines()
    rows.extend(P('oracle/schedules').read_text().splitlines())
    rows.extend(P('oracle/local-cases').read_text().splitlines())
    report['vectors']=len(rows)
    for i,line in enumerate(rows):
        kind,*args=line.split(' ')
        expected=args.pop()
        prefix=''
        if kind=='inventory':
            import schedule
            yield schedule.inventory(i,args,expected)
            continue
        if kind=='schedule':
            import schedule
            yield schedule.replay(i,args,expected)
            continue
        if kind=='paths':
            yield collisions(i,args,expected)
            continue
        a=literal(args[0])
        if kind=='local_case' and expected=='-':expected=''
        if kind=='local_panic':
            yield f"""pub fn test_web_output_{i}() -> bool:
	var dst: FixedArray[u8,128]=fixed_new()
	if web_output_replay_parts(script: {a}, edit dst: dst.as_mut_slice())!={-3-int(expected)}: return false
	return web_local_delivery_check(script: {a}, edit dst: dst.as_mut_slice())=={-3-int(expected)}
"""
            continue
        if kind=='result':
            count,policy=map(int,args)
            prefix="""	var ends: FixedArray[u32,3]=fixed_new()
	var raw: FixedArray[u64,3]=fixed_new()
	var sizes: FixedArray[u64,3]=fixed_new()
	for j in 0..<3:
		ends[j]=j+1
		raw[j]=as_u64(j)+7
		sizes[j]=as_u64(j)+2
"""
            n=0 if policy else count
            call=f'web_output_result(names: b"{"abc"[:count]}", ends: ends.as_slice().take({count}), raw: raw.as_slice().take({count}), sizes: sizes.as_slice().take({count}), policy: {policy}, testing: true, distinct: {n}, work: {7*n}'
        elif kind=='summary':call=f'web_output_summary(count: {args[0]}'
        elif kind=='config':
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
        elif kind in ('local','local_case'):call=f'web_local_delivery_check(script: {a}'
        elif kind=='sha':call=f'web_output_revision(data: {a}'
        elif kind=='fold':call=f'web_output_folded(name: {a}'
        elif kind=='scheme':call=f'web_append_scheme(scheme: {a}'
        elif kind=='sheet':call=f'web_document_sheet(css: {a}'
        elif kind=='html':call=f'web_delivery_attach_prepared(name: {a}, data: {literal(args[1])}'
        else: raise ValueError(kind)
        n=len(expected)//2
        if kind in ('local','local_case'):
            prefix=f"""	var small: FixedArray[u8,{max(1,n)}]=fixed_new()
	if web_output_replay_parts(script: {a}, edit dst: small.as_mut_slice())!={n} or not small.as_slice().eq_at(0,{literal(expected)}): return false
"""
        yield f'''pub fn test_web_output_{i}() -> bool:
{prefix}	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	let n={call}, edit dst: dst.as_mut_slice())
	return n=={n} and dst.as_slice().eq_at(0,{literal(expected)})
'''
    yield P('oracle/private.lsrk').read_text()

def collisions(i, args, expected):
    mode,raw,folded=args
    def packed(label,data):
        words=data.split(',')
        code=f'\tlet {label}={literal("".join(words))}\n'
        code+=f'\tvar {label}_ends: FixedArray[u32,{len(words)}]=fixed_new()\n'
        end=0
        for j,s in enumerate(words):
            end+=len(s)//2
            code+=f'\t{label}_ends[{j}]={end}\n'
        return code
    body=f'pub fn test_web_output_{i}() -> bool:\n'+packed('names',raw)
    cap=max(1,len(expected)//2)
    body+=f'\tvar dst: FixedArray[u8,{cap}]=fixed_new()\n'
    if mode=='agent':
        body+='\tlet n=web_output_agent_attach(names:, ends: names_ends.as_slice(), edit dst: dst.as_mut_slice())\n'
    else:
        body+=packed('keys',folded)
        body+='\tvar pair: FixedArray[u32,2]=fixed_new()\n'
        assets,publishing={'publish':(0,'true'),'assets':(2,'false')}[mode]
        body+=f'\tlet kind=web_check_document_assets(keys:, ends: keys_ends.as_slice(), assets: {assets}, publishing: {publishing}, edit pair: pair.as_mut_slice())\n'
        if expected=='-': return body+'\treturn kind==0\n'
        body+='\tif kind==0: return false\n'
        for index,label in enumerate(['previous','name']):
            body+=f'\tlet off{index}=web_output_start(ends: names_ends.as_slice(), i: pair[{index}])\n'
            body+=f'\tlet {label}=names.tail(off{index}).take(names_ends[pair[{index}]]-off{index})\n'
        body+='\tlet n=web_output_conflict(kind:, previous:, name:, edit dst: dst.as_mut_slice())\n'
    return body+f'\treturn n=={cap} and dst.as_slice().eq_at(0,{literal(expected)})\n'
