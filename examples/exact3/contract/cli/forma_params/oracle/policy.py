def tests(oracle,literal):
    body="""
@export_abi
pub fn test_cli_fp_fold_policy() -> bool:
"""
    for state,success,failure in [(0,1,1),(1,2,7),(2,3,8),(3,4,7),(4,5,8),(5,6,7),(6,4294967295,4294967295)]:
        for ok,value in [('true',success),('false',failure)]:
            body+=f'\tif cli_fold_with(state: {state},ok: {ok})!={value}: return false\n'
    body+="""
	var ids: FixedArray[u32,3]=fixed_new()
	ids[0]=8
	ids[1]=4
	ids[2]=8
	if cli_fp_packaged(ids: ids.as_slice(),source: 8,line: 1048575)!=269484031: return false
	if cli_fp_packaged(ids: ids.as_slice(),source: 4,line: 1)!=269484033: return false
	if cli_fp_packaged(ids: ids.as_slice(),source: 5,line: 1)!=1: return false
	if cli_fp_packaged(ids: ids.as_slice(),source: 8,line: 1048576)!=4296015872: return false
	if cli_fp_packaged(ids: ids.as_slice(),source: 4,line: 536870912)!=9126805504: return false
	return true

@export_abi
pub fn test_cli_fp_edit_policy() -> bool:
"""
    for staged,rows in [('true',[(1,1),(3,7),None,(5,7),None,(6,6),None]),('false',[(1,1),(2,7),(3,7),(6,4),(7,8),None,None])]:
        for state,row in enumerate(rows):
            for ok,value in zip(['true','false'],row or [4294967295]*2):
                body+=f'\tif cli_edit_design_token_in(state: {state},staged: {staged},ok: {ok})!={value}: return false\n'
    body+='\tvar dst: FixedArray[u8,128]=fixed_new()\n'
    for call,x in [
        ('cli_edit_design_token(found: false,failed: true','The app has no design. Add app.forma or select a design in app.json.'),
        ('cli_edit_design_token(found: true,failed: true','the app did not load; repair it before editing its design'),
        ('cli_edit_design_token(found: true,failed: false',''),
        ('cli_fp_restore(error: b"disk",restore: b"stale"','disk; restoring the design failed: stale')]:
        n=len(x)
        body+=f'\tif {call},edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false\n'
        if x:
            body+=f'\tif not dst.as_slice().eq_at(0,{literal(x.encode())}): return false\n'
            body+=f'\tif {call},edit dst: dst.as_mut_slice().take_mut({n-1}))!=-1: return false\n'
    return body+r'''
	if cli_fp_restore(error: b"\xff",restore: b"",edit dst: dst.as_mut_slice())!=-2: return false
	return cli_fp_restore(error: b"",restore: b"\xff",edit dst: dst.as_mut_slice())==-2
'''
