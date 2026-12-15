def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def replay(lines):
    yield open("oracle/schema_test.lsrk").read()
    yield open("oracle/codec_test.lsrk").read()
    for i,row in enumerate(lines):
        op,*args=row.split()
        args=['' if arg=='.' else arg for arg in args]
        if op=='limits':
            yield f"""pub fn test_obs_limits() -> bool:
	return OBS_PERSIST_LIMIT=={args[0]} and OBS_MAX_BYTES=={args[1]} and OBS_MAX_VALUES=={args[2]}
"""
        elif op=='quote':
            a,b=args
            yield f"""pub fn test_obs_{i}() -> bool:
	var dst: FixedArray[u8, 256]=fixed_new()
	let n=obs_quote(s: {lit(a)}, edit dst: dst.as_mut_slice())
	if n!={len(b)//2}: return false
	return dst.as_slice().eq_at(0,{lit(b)})
"""
        elif op=='plan':
            types,fields,names=args
        else:
            code=[f'pub fn test_obs_{i}() -> bool:']
            def emit(s): code.append('\t'+s)
            def words(name,h):
                emit(f'var {name}: FixedArray[u32,{max(1,len(h)//8)}]=fixed_new()')
                if h:
                    emit(f'let raw{name}={lit(h)}')
                    emit(f'for j in 0..<{len(h)//8}: {name}[j]=raw{name}.read_u32_le(j*4)')
                return f'{name}.as_slice().take({len(h)//8})'
            def check(h):
                if h: emit(f'if not dst.as_slice().eq_at(0,{lit(h)}): return false')
                emit('return true')
            emit('var dst: FixedArray[u8,256]=fixed_new()')
            if op=='string':
                s,h=args
                emit(f'let n=obs_string(s: {lit(s)}, edit dst: dst.as_mut_slice())')
                emit(f'if n!={-1 if h=="-" else len(h)//2}: return false')
                check('' if h=='-' else h)
            elif op=='admit':
                emit(f'return obs_admit({args[0]})=={args[1]}')
            elif op=='schema':
                t,f,q,b,h=args
                emit('var buf: FixedArray[u8,2048]=fixed_new()')
                emit('var memo: FixedArray[u8,4096]=fixed_new()')
                emit(f'let n=obs_schema(types: {words("ty",t)}, fields: {words("fld",f)}, slots: {words("slots",q)}, names: {lit(b)}, edit buf: buf.as_mut_slice(), edit memo: memo.as_mut_slice(), edit dst: dst.as_mut_slice())')
                if h=='-': emit('return n==2')
                else:
                    emit('if n!=1: return false')
                    check(h)
            elif op=='read':
                t,obs,s,at,r,h=args
                emit('var rows: FixedArray[u32,256]=fixed_new()')
                emit('var meta: FixedArray[u32,1]=fixed_new()')
                emit(f'let n=obs_decode(s: {lit(s)}, root: {t}, observed: {obs}, types: {words("ty",types)}, fields: {words("fld",fields)}, names: {lit(names)}, edit rows: rows.as_mut_slice(), edit text: dst.as_mut_slice(), edit meta: meta.as_mut_slice())')
                emit(f'if n!={len(r)//8} or meta[0]!={at}: return false')
                if r:
                    emit(f'let expected={lit(r)}')
                    emit("""for j in 0..<n:
		if j%3==0:
			if expected.read_u32_le(4*j)==0 and expected.read_u64_le(4*j+4)==0x7ff8000000000000:
				let bits=(as_u64(rows[j+2])<<32)|as_u64(rows[j+1])
				if (bits&0x7fffffffffffffff)<=0x7ff0000000000000: return false
				rows[j+1]=0
				rows[j+2]=0x7ff80000
		if rows[j]!=expected.read_u32_le(4*j): return false""")
                check(h)
            elif op=='write':
                r,b,h=args
                emit('var stack: FixedArray[u32,64]=fixed_new()')
                emit(f'let n=obs_encode(rows: {words("rows",r)}, text: {lit(b)}, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())')
                emit(f'if n!={len(h)//2}: return false')
                check(h)
            else: raise ValueError(op)
            yield '\n'.join(code)+'\n'
