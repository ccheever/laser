def reservation(args):
    op,h,l,a,r,present,value=args
    if op=='0':
        return f'\tif ad_reserve(edit slot: slot.as_mut_slice(), hi: {h}, lo: {l}, attempt: {a}, revision: {r})!={str(value=="1").lower()}: return false\n'
    code=''
    if op=='1':
        code=f'\tlet _=ad_release(edit slot: slot.as_mut_slice(), hi: {h}, lo: {l})\n'
    code+=f'\tif ad_admits(slot: slot.as_slice(), hi: {h}, lo: {l}, attempt: {a})!={present}: return false\n'
    if present=='true': code+=f'\tif slot[4]!={value}: return false\n'
    return code

def fence(i,args):
    mode,live,passed,calls,publish=args
    return f'''pub fn test_ad_{i}() -> bool:
	if ad_passed(opened: 1, live: {live})!={passed}: return false
	var n: u32=0
	var ready=false
	for i in 0..<{[1,0,2,1][int(mode)]}:
		let action=ad_fence(opened: 1, live: {live}, available: n==0)
		if action==1:
			n+=1
			ready=true
		if action==2: ready=false
	return n=={calls} and ad_publish(held: {str(mode!='3').lower()}, called: ready)=={publish}
'''
