def literal(data):
    return 'b"' + ''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in data) + '"'

def replay(cases):
    tests = [open('oracle/reads.lsrk').read()]
    for i, line in enumerate(cases.splitlines()):
        entry, kind, words, src, status, answer = line.split("\t")
        src = literal(bytes.fromhex(src))
        expected = bytes.fromhex(answer)
        n = len(expected)
        data = [int(x) for x in words.split(',') if x]
        test = f"pub fn test_web_timers_{entry}_{i}() -> bool:\n\tfacets fuel\n"
        if data or entry not in ('turn','interval','retire','enabled'):
            packed=literal(b''.join(w.to_bytes(4,'little') for w in data))
            test+=f"""	var args: FixedArray[u32, {max(len(data),1)}]=fixed_new()
	let raw={packed}
	for i in 0..<{len(data)}:
		args[i]=raw.read_u32_le(i*4)
	let w=args.as_slice().take({len(data)})
"""
        if entry in ('action','enabled'):
            call=f'web_clock_action(all_ops: w.take({kind}), reached: w.tail({kind}))' if entry=='action' else f'web_clock_enabled({kind})'
            tests.append(test+f'	return {call}=='+('true' if expected==b'1' else 'false')+'\n')
            continue
        d='edit dst: dst.as_mut_slice()'
        ds=d+', edit status: state.as_mut_slice()'
        calls={
            'reads':f'web_timers_read_names(words: w, split: {kind}, text: {src}, {d})',
            'admit':f'web_wall_time_admit(data: w, text: {src}, {ds})',
            'row':f'web_wall_time_emit_wide(high: {kind}, data: w, text: {src}, {ds})' if kind!='0' else f'web_wall_time_emit(data: w, text: {src}, {ds})',
            'events':f'web_wall_time_events(dev: {kind}, ends: w, text: {src}, {d})',
            'sample':f'web_wall_time_sample(dev: {kind}, data: w, text: {src}, {d})',
            'turn':f'web_turn_work_emit(kind: {kind}, src: {src}, {ds})',
            'preflight':f'web_clock_preflight(src: {src}, action: as_u8(w[0]), delivery: as_u8(w[1]), count: w[2], {ds})',
            'clock':f'web_clock_emit(data: w, text: {src}, {ds})',
            'cold':f'web_clock_cold_origin(reads: w.take({kind}), selected: w.tail({kind}), {d})',
            'handoff':f'web_clock_handoff_wide(indices: w, {d})' if kind=='1' else f'web_clock_handoff(indices: w, {d})',
            'interval':f'web_clock_interval(src: {src}, {ds})',
            'requirement':f'web_clock_reason(code: web_clock_requirement(snapshot: {kind}, rows: w), {d})',
            'retire':f'web_clock_retire(frames: {kind}, {d})',
        }
        call=calls[entry]
        test+=f"""	var dst: FixedArray[u8, {max(n,1)}]=fixed_new()
	var state: FixedArray[u8, 1]=fixed_new()
"""
        if ds in call: test+='	state[0]=99\n'
        tests.append(test+f"""	let count={call}
	return count=={n} and state[0]=={status} and dst.as_slice().eq_at(0,{literal(expected)})
""")
    return '\n'.join(tests)
