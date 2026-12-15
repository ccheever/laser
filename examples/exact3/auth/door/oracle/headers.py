def header(i,args,lit):
    field,value,seal,reply,answer,calls,status,expected=args
    if expected=='-': expected=''
    s=f'''pub fn test_ad_{i}() -> bool:
	var dst: FixedArray[u8, 512]=fixed_new()
	var job: FixedArray[u32, 5]=fixed_new()
'''
    def step(code,ans):
        return f'ad_fill(header: {lit(field)}, value: {lit(value)}, seal: {lit(seal)}, reply: {code}, answer: {lit(ans)}, edit job: job.as_mut_slice(), edit dst: dst.as_mut_slice())'
    call=step(0,'')
    for event in filter(None,calls.split(',')):
        action,name=event[0],event[1:]
        s+=f'''	if {call}!={action}: return false
	if job[4]-job[3]!={len(name)//2}: return false
	if not ad_check_name(value: {lit(value)}, at: job[3], name: {lit(name)}): return false
'''
        call=step(int(bytes.fromhex(name)==b'auth.access_token'),'') if action=='1' else step(reply,answer)
    return s+f'''	if {call}!={status}: return false
	return job[2]=={len(expected)//2} and dst.as_slice().eq_at(0, {lit(expected)})
'''
