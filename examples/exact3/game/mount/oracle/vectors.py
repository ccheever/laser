def forecast(root):
    for i,line in enumerate((root/"oracle/forecast.txt").read_text().splitlines()):
        p,h,s,b,d,a,t,w,n,r,x,y,z=line.split()
        yield f"""pub fn test_gm_clock{i}() -> bool:
	facets no_gc
	var buf: FixedArray[u64, 2]=fixed_new()
	var cap: u64=0
"""
        if int(h): yield f"\tcap=gm_cap({h})\n"
        for start in ([s,n] if s!=n else [s]):
            yield f"\tlet v{start}=gm_wait(interval: {p}, minimum: cap, start: {s}, now: {start}, bound: {b}, deadline: {d}, asking: {a}, timed: {t}, interrupted: {w}, edit result_words: buf.as_mut_slice())\n"
            if start!=n: yield f"\tif v{start}!=1 or buf[0]!={int(n)-int(s)}: return false\n"
        yield f"\tif v{n}!={r} or gm_wall(epoch: {s}, now: {n})!={z}: return false\n"
        if r=="4": yield f"\tif buf[0]!={x} or buf[1]!={y}: return false\n"
        yield "\treturn true\n"
    yield """pub fn test_gm_route() -> bool:
	facets no_gc
	if gm_forecast(op: 0, value: 0)!=0 or gm_forecast(op: 0, value: 1)!=1: return false
	if gm_forecast(op: 1, value: 78)!=78: return false
	if gm_forecast(op: 2, value: 1)!=1 or gm_forecast(op: 2, value: 2)!=2: return false
	if gm_forecast(op: 2, value: 3)!=0: return false
	if gm_forecast(op: 3, value: 0)!=1 or gm_forecast(op: 3, value: 1)!=2: return false
	if gm_forecast(op: 4, value: 0)!=1: return false
	return gm_forecast(op: 7, value: 8)==8
"""
    yield """pub fn test_gm_nanos() -> bool:
	facets no_gc
	var t: FixedArray[u64, 1]=fixed_new()
	if gm_nanos(seconds: 0, fraction: 0, before_epoch: true, wall: true, edit value: t.as_mut_slice()): return false
	if gm_nanos(seconds: 18446744073, fraction: 709551616, before_epoch: false, wall: true, edit value: t.as_mut_slice()): return false
	if gm_nanos(seconds: 18446744074, fraction: 0, before_epoch: false, wall: true, edit value: t.as_mut_slice()): return false
	if not gm_nanos(seconds: 18446744073, fraction: 709551615, before_epoch: false, wall: true, edit value: t.as_mut_slice()): return false
	if t[0]!=18446744073709551615: return false
	if not gm_nanos(seconds: 1, fraction: 17, before_epoch: false, wall: false, edit value: t.as_mut_slice()) or t[0]!=1000000017: return false
	if not gm_nanos(seconds: 18446744074, fraction: 0, before_epoch: false, wall: false, edit value: t.as_mut_slice()): return false
	if gm_forecast(op: 8, value: 0)!=1 or gm_forecast(op: 9, value: 1)!=0: return false
	if gm_forecast(op: 10, value: 0)!=1 or gm_forecast(op: 11, value: 1)!=0: return false
	if gm_forecast(op: 12, value: 1)!=0 or gm_forecast(op: 13, value: 0)!=1: return false
	return t[0]==18446744073709551615 and gm_forecast(op: 14, value: 0)==1
"""
