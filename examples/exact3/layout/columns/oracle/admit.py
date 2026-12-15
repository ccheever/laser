def replay(rows):
    test="""pub fn test_lc_admit() -> bool:
\tfacets no_gc, fuel
\tvar c: FixedArray[u32,4]=fixed_new()
"""
    for a,n,f,b,t,left,spent in map(str.split,rows.splitlines()):
        test+=f"""\tc[0]={a}
\tc[1]=0
\tc[2]={b}
\tc[3]=0
\tif lc_intrinsic_step(edit cursor: c.as_mut_slice(), children: {n}, flags: {f})!={t} or c[2]!={left} or c[3]!={spent}: return false
"""
    return test+'\treturn true\n'
