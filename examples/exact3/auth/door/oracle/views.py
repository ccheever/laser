def view(i,kind,args):
    if kind=='view':
        step,phase,part,settled,landed,gen,steps,held=args
        return f'''pub fn test_ad_view_{step}() -> bool:
	if ad_phase({phase})!={phase} or ad_partition({phase})!={part}: return false
	if ad_landed(stage: {phase}, outstanding: 0)!={landed}: return false
	return ad_settled(stage: {phase}, outstanding: 0, busy: false, waiting: false)=={settled}
'''
    issued,current,sent=args
    return f'''pub fn test_ad_retired() -> bool:
	let live=ad_live(hi: 1, lo: 2, generation: {current}, login: 3, verified: 4, opened: 4, issued_hi: 1, issued_lo: 2, issued_generation: {issued}, issued_login: 3)
	return (ad_dispatch(busy: false, live:, resend: true, cancelled: false)!=0)=={sent}
'''
