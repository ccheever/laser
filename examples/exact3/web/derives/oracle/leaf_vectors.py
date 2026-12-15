def case(i, args, result, literal):
    mode, flags, src, bad = args
    n = len(result)//2
    size = n if bad == '0' else len(src)//2+512
    call = f'web_leaf_updates_emit(mode: {mode}, flags: {flags}, src: {literal(src)}, inputs: inputs.as_slice(), edit problem: error.as_mut_slice(), edit dst: buf.as_mut_slice()'
    if bad == '1':
        action = f"""if {call})!=-3: return false
	if web_derives_hook_error(hook: error[0], edit dst: buf.as_mut_slice())!={n}: return false"""
    else:
        action = f"""if {call}.take_mut({n-1}))!=-1: return false
	if {call})!={n}: return false"""
    return f"""pub fn test_web_leaf_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8, {size}]=fixed_new()
	var error: FixedArray[u32, 1]=fixed_new()
	var inputs: FixedArray[u32, 3]=fixed_new()
	inputs[1]=2
	inputs[2]=12
	{action}
	return buf.as_slice().eq_at(0, {literal(result)})
"""
