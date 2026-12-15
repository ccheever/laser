def flight(data):
    clock,second,whole=[r.split()[1:] for r in data if r.split()[0] in ("clock","flight","whole")]
    rev,gen,base,ack,repeat,late=clock
    version,ticket,draw,prior,only,refuse=second
    last,full,success=whole
    return f"""
pub fn test_ce_drawing_flight() -> bool:
	var c: FixedArray[u64, 12]=fixed_new()
	var h: FixedArray[u64, 3]=fixed_new()
	if not ce_drawing_clock(edit c: c.as_mut_slice(), session: 1): return false
	if ce_core_drawing_take_canvas_revision(c: c.as_slice(), mounting: false)!=1: return false
	if ce_drawing_source(c: c.as_slice(), core: true, ready: false)!=1: return false
	if not ce_drawing_publish_clock(edit c: c.as_mut_slice(), core: true, revision: 1, generation: {gen}, native: true, whole: true, base: {base}, edit header: h.as_mut_slice()): return false
	if h[0]!={rev} or h[1]!={gen} or h[2]!={base}: return false
	if ce_core_drawing_take_canvas_revision(c: c.as_slice(), mounting: false)!=0: return false
	if ce_drawing_ack(c: c.as_slice(), session: 1, revision: {rev}, generation: {gen}, refuse: false)!=12884901888: return false
	if ce_core_drawing_acknowledge_canvas(edit c: c.as_mut_slice(), revision: {rev}, result: 0)!={ack}: return false
	if ce_drawing_ack(c: c.as_slice(), session: 1, revision: {rev}, generation: {gen}, refuse: false)!=4294967296+{repeat}: return false
	if ce_drawing_ack(c: c.as_slice(), session: 1, revision: {rev}, generation: {gen}, refuse: true)!={late}: return false
	if ce_drawing_ticket({version})!={ticket}: return false
	if ce_drawing_source(c: c.as_slice(), core: false, ready: true)!=2: return false
	if not ce_drawing_publish_clock(edit c: c.as_mut_slice(), core: false, revision: 0, generation: 1, native: true, whole: false, base: 0, edit header: h.as_mut_slice()): return false
	if ce_core_drawing_drawing_only(c.as_slice())!={only} or h[0]!={draw} or h[2]!={prior}: return false
	if ce_drawing_ack(c: c.as_slice(), session: 1, revision: {draw}, generation: {gen}, refuse: true)!=8589934592: return false
	if ce_core_drawing_refuse_canvas(edit c: c.as_mut_slice(), revision: {draw}, result: 0)!={refuse}: return false
	if ce_core_drawing_take_canvas_revision(c: c.as_slice(), mounting: false)!=2: return false
	if not ce_drawing_publish_clock(edit c: c.as_mut_slice(), core: true, revision: 2, generation: {gen}, native: true, whole: {str(full=="1").lower()}, base: 0, edit header: h.as_mut_slice()): return false
	if h[0]!={last}: return false
	return ce_core_drawing_acknowledge_canvas(edit c: c.as_mut_slice(), revision: {last}, result: 0)=={success}
"""
