"""Replay the per-case input sequences. Repeated states use the same comparison."""
def flag(n):
    return ["false","true"][int(n)]

def call(row):
    op,*a=row.split()
    if op=="action":
        labels="checking active batch posting waiting empty diff reclaim cold".split()
        args=", ".join(k+": "+flag(v) for k,v in zip(labels,a))
        return f"return la_job_next({args})=={a[-1]}"
    if op=="hold":
        active,batch,posting,n,m,c,want=a
        return f"return la_job_write_held(active: {flag(active)}, batch: {flag(batch)}, posting: {flag(posting)}, requested: {n}, received: {m}, cancellations: {c})=={flag(want)}"
    if op=="pool":
        return f"return la_job_pool_slot({a[0]})=={a[1]}"
    if op=="budget":
        r,s,n,ok,left,cost=a
        return f"""var b=LaBudget(remaining: {r}, spent: {s})
	let ok=la_budget_charge(edit budget: b, units: {n})
	return ok=={flag(ok)} and b.remaining=={left} and b.spent=={cost}"""
    if op=="cold":
        rec,solver,boxed,patched,bookmark,lanes,want=a
        return f"return la_cold_tx_root(recording: {flag(rec)}, solver: {solver}, boxed: {flag(boxed)}, patched: {flag(patched)}, bookmarked: {flag(bookmark)}, lanes: {flag(lanes)})=={flag(want)}"
    if op=="factory":
        return f"""let item=la_solver_registry_factory(r: la_solver_registry_new(18), solver: {a[0]})
	return item.present=={flag(int(a[0])==0)}"""
    if op=="rtl":
        start,end,level,present,previous,cluster,want=a
        return f'''let req=LaShapeRequest(paragraph: LaSpan(start: 0, count: 7), shared: la_job_none(), target: LaRange(start: {start}, end: {end}), context: LaRange(start: 0, end: 7), font: la_font_id(4), features: 0, level: {level}, script: 0, lang: 0)
	let glyph=LaGlyph(id: 0, advance: 0x41200000, x_offset: 0, y_offset: 0, cluster: {cluster})
	return la_shape_request_accepts_glyph(req:, store: b"x\\xc3\\xa9\\xe6\\xb0\\xb4z", glyph:, previous: LaOptionalId(present: {flag(present)}, id: {previous}))=={flag(want)}'''
    raise ValueError(row)

def replay_calls(corpus):
    src=[]
    for i,row in enumerate(corpus["rows"]):
        src.append(f"fn la_jobs_trace_{i}() -> bool:\n\t{call(row)}\n")
    assert len(corpus["rows"])<=256
    src.append("fn la_jobs_trace(index: u8) -> bool:")
    for i,row in enumerate(corpus["rows"]):
        src.append(f"\tif index=={i}: return la_jobs_trace_{i}()")
    src.append("\treturn false\n")
    for case,seq in corpus["cases"].items():
        for pos in range(0,len(seq),512):
            data="".join(f"\\x{i:02x}" for i in seq[pos:pos+512])
            src.append(f'''pub fn test_la_jobs_trace_{case}_{pos}() -> bool:
	facets fuel
	let inputs=b"{data}"
	for i in 0..<inputs.len:
		if not la_jobs_trace(inputs[i]): return false
	return true
''')
    return "\n".join(src)
