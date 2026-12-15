def replay(data,lit):
    tests=''
    for idx,line in enumerate(data.splitlines()):
        kind,s,a,want=line.split('\t')
        first=lit(bytes.fromhex(s))
        second=lit(bytes.fromhex(a))
        expected=bytes.fromhex(want)
        call={'1':f'cli_check_manifest(s: {first}, allowed: {second}',
              '3':f'cli_terminal_check(s: {first}',
              '4':f'cli_watch_check(s: {first}'}[kind]
        tests+=f'''
pub fn test_cli_profiles_{kind}_{idx}() -> bool:
\tfacets no_gc, fuel
\tvar dst: FixedArray[u8, {max(1024,len(expected)*2)}]=fixed_new()
\tlet size={call}, edit dst: dst.as_mut_slice())
\treturn size=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
'''
    return tests
