def name_boundary(packet,answer):
    from replay import literal
    # The first eight bytes hold both lengths. A name must fit in full
    # before even its header is published. Keep a canary beyond the loan.
    size=int.from_bytes(answer[:4],'little')
    end=8+size
    assert size==18 and len(answer)>end
    return f"""pub fn test_cli_name_crosses_end() -> bool:
	let p={literal(packet)}
	var buf: FixedArray[u8,{end+1}]=fixed_new()
	var fault: FixedArray[u32,1]=fixed_new()
	if cli_shared_expressions(p:, edit dst: buf.as_mut_slice().take_mut(10), edit fault: fault.as_mut_slice())!=-1: return false
	for stop in 0..<{end}:
		if cli_shared_expressions(p:, edit dst: buf.as_mut_slice().take_mut(stop), edit fault: fault.as_mut_slice())!=-1: return false
		for j in 0..<{end+1}:
			if buf[j]!=0: return false
	if cli_shared_expressions(p:, edit dst: buf.as_mut_slice().take_mut({end}), edit fault: fault.as_mut_slice())!=-1: return false
	return buf.as_slice().read_u32_le(0)=={size} and buf.as_slice().eq_at(8,{literal(answer[8:end])}) and buf[{end}]==0
"""

def checked(work,labels):
    import replay
    tests=replay.checked(work,labels)
    if 'prop-sharing.3' in labels:
        packet=work/'cases/prop-sharing.3.in'
        tests+=name_boundary(packet.read_bytes(),packet.with_suffix('.out').read_bytes())
    return tests
