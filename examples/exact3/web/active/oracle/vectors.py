from pathlib import Path

def publication(lit):
    tests=''
    for i,want in enumerate(Path('oracle/build.tsv').read_text().splitlines()):
        tests+=f'''
pub fn test_web_active_command_{i}() -> bool:
	facets fuel
	var d: FixedArray[u8,256]=fixed_new()
	let n=web_active_build_payload(mode: 0, step: {i}, edit dst: d.as_mut_slice())
	return n=={len(want)//2} and d.as_slice().eq_at(0,{lit(want)})
'''
    for i,row in enumerate(Path('oracle/walks.tsv').read_text().splitlines()):
        code,*words=row.split()
        tests+=f'''
pub fn test_web_active_walk_{i}() -> bool:
	facets fuel
	var roots: FixedArray[u64,1]=fixed_new()
	roots[0]={len(code)//2}
	var none: FixedArray[u32,1]=fixed_new()
	var stack: FixedArray[u64,16]=fixed_new()
	var dst: FixedArray[u64,{len(words)}]=fixed_new()
	let n=web_active_walk(mode: 0, wanted: 0, router: 0, data: {lit(code)}, roots: roots.as_slice(), derives: roots.as_slice().take(0), resources: roots.as_slice().take(0), ends: none.as_slice().take(0), init: roots.as_slice().take(0), seeds: none.as_slice().take(0), edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())
	if n!={len(words)}: return false
'''
        for j,word in enumerate(words):
            tests+=f'\tif dst[{j}]!={word}: return false\n'
        tests+='\treturn true\n'
    for i,row in enumerate(Path('oracle/web.tsv').read_text().splitlines()):
        op,tag,raw,status,want=row.split(' ')
        if raw=='-': raw=''
        if want=='-': want=''
        t=lit(raw)
        args={
            'factory':f'auth_factory(declared: {tag}, name: {t}, request: b"\\xc6\\x92"',
            'seen':f'auth_seen(declared: {tag}, name: {t}, decode: b"read()"',
            'reply':f'auth_reply_fields(declared: {tag}, src: {t}',
            'script':f'account_script(pages: {tag}, gated: 0',
            'refusal':f'auth_refusal(declared: {tag}, router: 0, split: 0, fragment: 0, embed: 0, live: {int(raw=="31")}, keeps: b""',
            'patch':f'replies_patch(sites: {tag}, src: {t}',
        }[op]
        call=f'web_active_{args}, edit dst: d.as_mut_slice()'
        tmp=''
        if op=='script':
            tmp='\tvar tmp: FixedArray[u8,16384]=fixed_new()\n'
            call+=', edit tmp: tmp.as_mut_slice()'
        tests+=f'''
pub fn test_web_active_{op}_{i}() -> bool:
	facets fuel
	var d: FixedArray[u8,{max(128,len(want)//2)}]=fixed_new()
{tmp}	var n={call})
'''
        if status=='1':
            hook='/*account.reply.raw*/' if op=='reply' else 'if(row.text!==undefined){'
            tests+=f'''	if n!=-4: return false
	n=web_events_hook_error(anchor: b"{hook}", edit dst: d.as_mut_slice())
'''
        tests+=f'\treturn n=={len(want)//2} and d.as_slice().eq_at(0,{lit(want)})\n'
    return tests+Path('oracle/ownership.lsrk').read_text()

def statements():
    expected=[
        'node:23','binding 23','handler 23','slot 23','n23','n23.onclick',
        'an event handler argument: x','an event handler: x',
        "return r.exact.verdict='CommitRefused';",'if(!x)y','try{',
        'finite(x,y);','var p0=x;','const x=y;','function d23(){','}d23();',
        "r.exact.verdict='Accepted';",'s23=x;','s23=v23;',
        "}catch(error){if(error.message!=='StringTooLong'&&!error.message.startsWith('NonFiniteValue '))throw error;x}",
        "r.exact={verdict:'Accepted',deliveries:[],work:[],cancelled:[]};",'drain();','const hidden=false;']
    tests='''
pub fn test_web_active_writer() -> bool:
	facets fuel
	var dst: FixedArray[u8,200]=fixed_new()
'''
    for part,site,want in [(i,23,t) for i,t in enumerate(expected)]+[(8,2,"return 'CommitRefused';"),(8,0,"return;")]:
        op=f'web_active_render(part: {part}, id: {site}, a: b"x", b: b"y", edit dst: dst.as_mut_slice()'
        tests+=f'''	if {op}.take_mut({len(want)-1}))!=-1: return false
	if {op}.take_mut({len(want)}))!={len(want)}: return false
	if not dst.as_slice().eq_at(0,b"{want}"): return false
'''
    return tests+r'''	if web_active_render(part: 23, id: 0, a: b"", b: b"", edit dst: dst.as_mut_slice())!=-3: return false
	if web_active_render(part: 0, id: 0, a: b"\xff", b: b"", edit dst: dst.as_mut_slice())!=-2: return false
	if web_active_render(part: 0, id: 0, a: b"", b: b"\xff", edit dst: dst.as_mut_slice())!=-2: return false
	var ends: FixedArray[u32,2]=fixed_new()
	ends[0]=1
	ends[1]=2
	let first=b"if(!isFinite(x))return;"
	if web_active_finite(data: b"x", ends: ends.as_slice().take(1), refusal: b"return;", edit dst: dst.as_mut_slice())!=as_i64(first.len): return false
	if not dst.as_slice().eq_at(0,first): return false
	let both=b"if(![x,y].every(isFinite))return;"
	if web_active_finite(data: b"xy", ends: ends.as_slice(), refusal: b"return;", edit dst: dst.as_mut_slice())!=as_i64(both.len): return false
	if not dst.as_slice().eq_at(0,both): return false
	if web_active_finite(data: b"xy", ends: ends.as_slice(), refusal: b"return;", edit dst: dst.as_mut_slice().take_mut(both.len-1))!=-1: return false
	if web_active_finite(data: b"x", ends: ends.as_slice(), refusal: b"", edit dst: dst.as_mut_slice())!=-3: return false
	if web_active_finite(data: b"x", ends: ends.as_slice().take(0), refusal: b"", edit dst: dst.as_mut_slice())!=-3: return false
	if web_active_finite(data: b"\xff", ends: ends.as_slice().take(1), refusal: b"", edit dst: dst.as_mut_slice())!=-2: return false
	if web_active_finite(data: b"", ends: ends.as_slice().take(0), refusal: b"\xff", edit dst: dst.as_mut_slice())!=-2: return false
	ends[1]=0
	return web_active_finite(data: b"x", ends: ends.as_slice(), refusal: b"", edit dst: dst.as_mut_slice())==-3
'''
