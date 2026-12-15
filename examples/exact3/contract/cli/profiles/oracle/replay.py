def replay(data,lit):
    tests=''
    for idx,line in enumerate(data.splitlines()):
        kind,s,a,want=line.split('\t')
        first=lit(bytes.fromhex(s))
        second=lit(bytes.fromhex(a))
        expected=bytes.fromhex(want)
        setup=''
        if kind=='2':
            setup=f'''\tvar names: FixedArray[u8, 1024]=fixed_new()
\tvar scratch: FixedArray[u32,4096]=fixed_new()
\tlet used=cli_handled(m: {second}, edit dst: names.as_mut_slice())
\tif used<0: return false
'''
        call={'2':f'cli_picker_check_manifest(s: {first}, m: {second}, names: names.as_slice().take(as_u32(used)), edit scratch: scratch.as_mut_slice()',
              '5':f'cli_handled(m: {second}',
              '1':f'cli_check_manifest(s: {first}, allowed: {second}',
              '3':f'cli_terminal_check(s: {first}',
              '4':f'cli_watch_check(s: {first}'}[kind]
        tests+=f'''
pub fn test_cli_profiles_{kind}_{idx}() -> bool:
\tfacets no_gc, fuel
\tvar dst: FixedArray[u8, {max(1024,len(expected)*2)}]=fixed_new()
{setup}\tlet size={call}, edit dst: dst.as_mut_slice())
\treturn size=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
'''
    return tests
