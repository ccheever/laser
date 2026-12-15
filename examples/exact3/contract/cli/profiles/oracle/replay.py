def replay(data,lit):
    tests=''
    for idx,line in enumerate(data.splitlines()):
        kind,s,a,want=line.split('\t')
        first=lit(bytes.fromhex(s))
        second=lit(bytes.fromhex(a))
        expected=b'' if want=='-' else bytes.fromhex(want)
        if kind=='0':
            tests+=f'''
pub fn test_cli_profiles_0_{idx}() -> bool:
\tfacets no_gc, fuel
\treturn cli_watch_plain({first})=={int.from_bytes(expected,'little')}
'''
            continue
        setup=''
        if kind in ('2','7','8'):
            setup=f'''\tvar names: FixedArray[u8, 1024]=fixed_new()
\tvar scratch: FixedArray[u32,4096]=fixed_new()
\tlet used=cli_handled(m: {second}, edit dst: names.as_mut_slice())
\tif used<0: return false
'''
        call={'9':f'cli_watch_paths(app: {first}, source: {second}',
              '6':f'cli_compile_loaded_watch(s: {first}, component: {second}, source: b"watch.contract"',
              '2':f'cli_picker_check_manifest(s: {first}, m: {second}, names: names.as_slice().take(as_u32(used)), edit scratch: scratch.as_mut_slice()',
              '5':f'cli_handled(m: {second}',
              '1':f'cli_check_manifest(s: {first}, allowed: {second}',
              '3':f'cli_terminal_check(s: {first}',
              '4':f'cli_watch_check(s: {first}'}['2' if kind in ('7','8') else kind]
        tests+=f'''
pub fn test_cli_profiles_{kind}_{idx}() -> bool:
\tfacets no_gc, fuel
\tvar dst: FixedArray[u8, {max(1024,len(expected)*2)}]=fixed_new()
{setup}\tlet size={call}, edit dst: dst.as_mut_slice())
\treturn size=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
'''
    return tests


def traces(data,lit):
    tests=''
    for i,row in enumerate(data.splitlines()):
        loaded,failure,ops=row.split('\t')
        tests+=f'''pub fn test_cli_profiles_trace_{i}() -> bool:
	facets no_gc, fuel
	let ops={lit(bytes.fromhex(ops))}
	var log: FixedArray[u32,30]=fixed_new()
	var req: FixedArray[u32,10]=fixed_new()
	for i in 0..<ops.len:
		let pos=i*5
		if cli_compile_watch_with_sites(session: 3, generation: 7, capture: {loaded}, loaded: {loaded}, history: log.as_slice().take(pos), edit request: req.as_mut_slice())!=4: return false
		if req[3]!=as_u32(ops[i]): return false
		if req[3]==25 and (req[4]!={loaded} or req[5]!=1 or req[6]!=1): return false
		for j in 0..<4: log[pos+j]=req[j]
	log[ops.len*5-1]={failure}
	return cli_compile_watch_with_sites(session: 3, generation: 7, capture: {loaded}, loaded: {loaded}, history: log.as_slice().take(ops.len*5), edit request: req.as_mut_slice())=={failure}

'''
    return tests
