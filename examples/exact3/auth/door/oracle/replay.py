def lit(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'

def replay(vectors):
    tests=[]
    slots=''
    for i,line in enumerate(vectors.splitlines()):
        kind,*args=line.split('\t')
        if kind=='parking':
            first,steps,duplicate,cancelled,remaining=args
            tests.append(f'''pub fn test_ad_park_{i}() -> bool:
	var flight: FixedArray[u64, 6]=fixed_new()
	let ask=ad_intercept(retry: false, was: 0, status: 401)
	let park=ask==2 and ad_can_park(was: 0, retry: false)
	if park!={first}: return false
	let issue=ad_advance_refresh(parked: park, busy: false, alive: false, joined: false, available: true, refresh_turn: 2, turn: 2)
	if issue!=2 or ad_issue(edit flight: flight.as_mut_slice(), hi: 1, lo: 2, revision: 3, turn: 2, wrap: false)!={steps}: return false
	if (ad_intercept(retry: false, was: 1, status: 401)==1)!={duplicate}: return false
	let was=ad_cancel(1)
	if (ad_intercept(retry: false, was:, status: 401)==1)!={cancelled}: return false
	let keep=ad_unpark(last: 2, owned: true, present: true, was: 1, same: true)==3
	return ad_advance_refresh(parked: keep, busy: false, alive: true, joined: false, available: true, refresh_turn: 2, turn: 2)=={remaining}
''')
            continue
        if kind=='denied':
            count,open_ticket,first,active,stale,more=args
            tests.append(f'''pub fn test_ad_denied_{i}() -> bool:
	var slot: FixedArray[u64, 5]=fixed_new()
	if not ad_attempt(edit state: slot.as_mut_slice(), event: 0, generation: 0, nonce: 0, wrap: false): return false
	if not ad_attempt(edit state: slot.as_mut_slice(), event: 1, generation: 7, nonce: 13, wrap: false): return false
	if slot[3]!={count} or (slot[1]==1)!={open_ticket}: return false
	var next: u32=0
	for i in 0..<4:
		next=ad_authorize(last: next, active: slot[1]!=0, callback: false)
		if next==3 and not ad_attempt(edit state: slot.as_mut_slice(), event: 3, generation: 0, nonce: 0, wrap: false): return false
	if (next==5)!={first} or (slot[1]!=0)!={active}: return false
	if (ad_authorize(last: 0, active: slot[1]!=0, callback: false)==0)!={stale}: return false
	return slot[3]=={more}
''')
            continue
        if kind=='native_product':
            valid,ok=args
            tests.append(f"""pub fn test_ad_native_launch_{i}() -> bool:
	var job: FixedArray[u32, 2]=fixed_new()
	if ad_launch(edit job: job.as_mut_slice(), native: true, supplied: false, success: false)!=1: return false
	if ad_launch(edit job: job.as_mut_slice(), native: true, supplied: false, success: false)!=2: return false
	let next=ad_startup(last: 1, failed: not {valid})
	let result=ad_launch(edit job: job.as_mut_slice(), native: false, supplied: false, success: next==2)
	return (result==4)=={ok} and (result==5)!={ok}
""")
            continue
        if kind=='product':
            session,epoch,calls,ok=args
            tests.append(f"""pub fn test_ad_product_{i}() -> bool:
	var j: FixedArray[u64, 7]=fixed_new()
	var made: u32=0
	for step in 0..<6:
		let request=ad_opener(edit job: j.as_mut_slice(), session: {session}, epoch: {epoch}, width: 0, height: 0, font: 0, opened: {ok}, pairs: true)
		if request==1: made+=1
		if request==0 or request==4: return (request==0)=={ok} and made=={calls} and j[1]=={session} and j[2]=={epoch}
	return false
""")
            continue
        if kind=='directory':
            epoch,requested,recorded=args
            tests.append(f'''pub fn test_ad_directory_{i}() -> bool:
	var stamp: FixedArray[u64, 2]=fixed_new()
	var why: FixedArray[u64, 2]=fixed_new()
	if not ad_capture(edit stamp: stamp.as_mut_slice(), opened: 1, revision: 17): return false
	let held=ad_fence(opened: stamp[0], live: 2, available: true)==1
	let next=ad_guard(op: 1, stamp: stamp.as_slice(), live: 2, epoch: {epoch}, checked: true, granted: held, edit reason: why.as_mut_slice())
	return next==5 and why[0]=={requested} and why[1]=={recorded}
''')
            continue
        if kind=='lease':
            wait,revision,mode,count,status=args
            tests.append(f"""pub fn test_ad_lease_{i}() -> bool:
	if ad_lease(wait: {wait}, acquired: false)!={1 if wait=='true' else 2}: return false
	let result=ad_hold(lease: {mode}, readable: {str(mode=='0').lower()}, expected: {revision}, committed: 0)
	return result=={status} and (result==0)=={str(count=='1').lower()}
""")
            continue
        if kind in ('error','classified','scrub','spent'):
            from decisions import decision
            tests.append(decision(i,kind,args,lit))
            continue
        if kind in ('view','dispatch'):
            from views import view
            tests.append(view(i,kind,args))
            continue
        if kind=='slot':
            from store import reservation
            slots+=reservation(args)
            continue
        if kind=='fence':
            from store import fence
            tests.append(fence(i,args))
            continue
        if kind=='header':
            from headers import header
            tests.append(header(i,args,lit))
            continue
        if kind=='record':
            names,outcome,state,a,b,ok,retryable,n,expected=args
            tests.append(f'''pub fn test_ad_{i}() -> bool:
	var dst: FixedArray[u8, {abs(int(n))}]=fixed_new()
	let n=ad_record(names: {lit(names)}, outcome: {outcome}, state: {state}, a: {lit(a)}, b: {lit(b)}, ok: {ok}, retryable: {retryable}, edit dst: dst.as_mut_slice())
	return n=={n} and dst.as_slice().eq_at(0, {lit(expected)})
''')
            continue
        tag,name=args
        assert kind=='state'
        tests.append(f'''pub fn test_ad_{i}() -> bool:
	var dst: FixedArray[u8, 11]=fixed_new()
	let n=ad_state_name(state: {tag}, edit dst: dst.as_mut_slice())
	return n=={len(name)} and dst.as_slice().eq_at(0, b"{name}")
''')
    tests.append('''pub fn test_ad_capacity() -> bool:
	var dst: FixedArray[u8, 10]=fixed_new()
	dst[0]=42
	if ad_state_name(state: 4, edit dst: dst.as_mut_slice())!=0: return false
	if ad_state_name(state: 3, edit dst: dst.as_mut_slice())!=0: return false
	return dst[0]==42 and ad_state_name(state: 0, edit dst: dst.as_mut_slice())==10
''')
    tests.append('pub fn test_ad_slots() -> bool:\n\tvar slot: FixedArray[u64, 5]=fixed_new()\n'+slots+'\treturn true\n')
    return '\n'.join(tests)
