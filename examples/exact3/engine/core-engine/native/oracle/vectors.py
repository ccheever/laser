import json,struct
from pathlib import Path as P

def blob(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def words(a):
    return blob(struct.pack('<%dI'%len(a),*a))

def array(name,a):
    return f'''	var {name}: FixedArray[u32,{max(len(a),1)}]=fixed_new()
	let {name}_bytes={words(a)}
	for k in 0..<{len(a)}: {name}[k]={name}_bytes.read_u32_le(k*4)
'''

def dialogs(retain=False):
    tests=''
    for j,line in enumerate(P('oracle/dialogs.jsonl').read_text().splitlines()):
        name,r,e,pool,status,answer=json.loads(line)
        tests+=f'''
// {name}
@export_abi
fn test_ce_dialog_{j}() -> bool:
{array("r",r)}{array("e",e)}	var stack: FixedArray[u32,{len(r)//16}]=fixed_new()
	var dst: FixedArray[u32,{len(r)}]=fixed_new()
	{f'if not ce_native_check_payload(r:r.as_slice(),e:e.as_slice().take({len(e)}),pool:{blob(pool)},dialog:true): return false' if retain else ''}
	let status=ce_native_dialog_publish(r:r.as_slice(),e:e.as_slice().take({len(e)}),pool:{blob(pool)},mode:1,edit stack:stack.as_mut_slice(),edit dst:dst.as_mut_slice())
	if status!={status}: return false
'''
        if status==0:
            tests+=f'''	let want={words(answer)}
	for k in 0..<{len(answer)}:
		if dst[k]!=want.read_u32_le(k*4): return false
'''
        tests+='	return true\n'
    return tests

def tabs():
    tests=''
    for j,line in enumerate(dict.fromkeys(P('oracle/tabs.jsonl').read_text().splitlines())):
        r,e,roots,entries,routes,pool,answer,data=json.loads(line)
        arrays=''.join(array(name,a) for name,a in zip(['r','e','roots','entries','routes'],[r,e,roots,entries,routes]))
        tests+=f'''
@export_abi
fn test_ce_tabs_{j}() -> bool:
{arrays}	var stack: FixedArray[u32,{len(r)}]=fixed_new()
	var work: FixedArray[u32,{len(r)//32}]=fixed_new()
	var dst: FixedArray[u32,{len(r)}]=fixed_new()
	var buf: FixedArray[u8,{len(data)+512}]=fixed_new()
	let status=ce_publish_tab_bars(r:r.as_slice(),e:e.as_slice().take({len(e)}),roots:roots.as_slice().take({len(roots)}),entries:entries.as_slice().take({len(entries)}),routes:routes.as_slice().take({len(routes)}),pool:{blob(pool)},images:false,portable:false,edit stack:stack.as_mut_slice(),edit work:work.as_mut_slice(),edit dst:dst.as_mut_slice(),edit buf:buf.as_mut_slice())
	if status!=0: return false
	let want={words(answer)}
	for k in 0..<{len(answer)}:
		if dst[k]!=want.read_u32_le(k*4): return false
	return buf.as_slice().eq_at(0,{blob(data)})
'''
    return tests

def nav():
    tests=''
    for j,line in enumerate(dict.fromkeys(P('oracle/nav.jsonl').read_text().splitlines())):
        r,e,pool,pushed,answer,texts=json.loads(line)
        n=len(r)//32
        b=len(pool)+len(r)
        tests+=f'''
@export_abi
fn test_ce_nav_{j}() -> bool:
{array("r",r)}{array("e",e)}	var pushed: FixedArray[u64,{max(1,len(pushed))}]=fixed_new()
'''
        for k,key in enumerate(pushed):
            tests+=f'	pushed[{k}]={key}\n'
        for name,size in [('ids',n),('facts',n),('ends',n),('stack',2*n),('shape',3*n+10),('dst',len(r))]:
            tests+=f'	var {name}: FixedArray[u32,{size}]=fixed_new()\n'
        tests+=f'''	var text: FixedArray[u8,{b}]=fixed_new()
	var buf: FixedArray[u8,{b}]=fixed_new()
	if not ce_native_check_payload(r:r.as_slice(),e:e.as_slice().take({len(e)}),pool:{blob(pool)},dialog:false): return false
	let status=ce_navigation_publish(r:r.as_slice(),e:e.as_slice().take({len(e)}),pool:{blob(pool)},pushed:pushed.as_slice().take({len(pushed)}),appkit:false,edit ids:ids.as_mut_slice(),edit facts:facts.as_mut_slice(),edit ends:ends.as_mut_slice(),edit stack:stack.as_mut_slice(),edit shape:shape.as_mut_slice(),edit dst:dst.as_mut_slice(),edit text:text.as_mut_slice(),edit buf:buf.as_mut_slice())
	if status!=0: return false
	let want={words(answer)}
	for k in 1..<{len(answer)}:
		let col=k%32
		if col==9 or col==10 or col==17 or col==18: continue
		if dst[k]!=want.read_u32_le(k*4): return false
'''
        for k,s in texts:
            t=s.encode()
            tests+=f'	if dst[{k+1}]!={len(t)} or not buf.as_slice().eq_at(dst[{k}],{blob(t)}): return false\n'
        tests+='	return true\n'
    return tests

def side():
    tests=''
    for k,line in enumerate(P('oracle/side.jsonl').read_text().splitlines()):
        kind,data,*rest=json.loads(line)
        s=blob(data.encode())
        tests+=f'''
@export_abi
fn test_ce_side_{k}() -> bool:
'''
        if kind=='gesture':
            expected,=rest
            tests+=f'''	var buf: FixedArray[u8,64]=fixed_new()
	let n=ce_native_gesture_spec(dataset:{s},edit dst:buf.as_mut_slice())
'''
            if expected is None:
                tests+='	return n==SC_NONE\n'
            else:
                b=expected.encode()
                tests+=f'	return n=={len(b)} and buf.as_slice().eq_at(0,{blob(b)})\n'
        else:
            tag,answer=rest
            tests+=f'''	var row: FixedArray[u64,11]=fixed_new()
	let code=ce_native_local_drop(pool:b"",accept:0,reject:0,wire:{s},event:{tag},edit dst:row.as_mut_slice())
'''
            if answer is None:
                tests+='	return code==5\n'
            else:
                checks=[f'row[{i}]=={n}' for i,n in zip([0,1,7,8],answer)]
                tests+='	return code==0 and '+' and '.join(checks)+'\n'
    return tests
