"""Small typed projections for boundaries and cases such as repeated spans."""
from pathlib import Path
import struct


def row(tag,name='',*children,span=1):
    def encode(pos):
        data=name.encode() if isinstance(name,str) else name
        end=pos+13+len(data)
        body=data
        for child in children:
            sub=child(end)
            end+=len(sub)
            body+=sub
        return struct.pack('<IIBI',end,span,tag,len(data))+body
    return encode


def guards(module,lit):
    extra=Path('oracle/guard_'+module+'.lsrk')
    tests=extra.read_text() if extra.exists() else ''
    if module=='orientationlock':
        attr=row(2,'orientationlock',row(9,'landscape'))
        view=row(1,'column',attr)
        boxed=row(1,'dialog',attr)
        computed=row(1,'column',row(2,'orientationlock',row(10,'landscape')))
        tests+='''
pub fn test_cli_profiles_orientation_limits() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,2048]=fixed_new()
'''
        def call(s,word=b'portrait'):
            return f'cli_check_manifest(s: {lit(s)}, allowed: {lit(word)}, edit dst: dst.as_mut_slice())'
        for s,word,n in [(b'',b'\xff',-2),(b'\xff',b'',-2),(computed(0),b'portrait',0),
                          (row(4,'Card',attr)(0),b'portrait',0),
                          (row(1,'dialog',row(1,'orientationlock'))(0),b'portrait',0)]:
            tests+=f'\tif {call(s,word)}!={n}: return false\n'
        for idx,item in enumerate([view,boxed]):
            single=call(row(8,'Root',item)(0))
            double=call(row(8,'Root',item,item)(0))
            tests+=f'\tlet len{idx}={single}\n\tif len{idx}<=0 or {double}!=len{idx}*2: return false\n'
        tests+='\treturn true\n'
    if module=='watch':
        local=row(14,'',row(15,'assets/'),row(10,'id'))
        uri=row(9,'https://example.org')
        bind=row(13,'',row(9,'calc(100%)'))
        action=row(1,'button',row(2,'press',row(9,'calc(100%)'),row(30,'press')))
        tab=row(6,'/',row(27))
        routes=row(7,'',tab)
        # Isolate one routes loan with a sentinel tab immediately beyond
        # its declared end. The helper must never visit that adjacent row.
        sentinel=routes(0)+tab(len(routes(0)))
        tests+=rf"""
pub fn test_cli_profiles_watch_expr_limits() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,512]=fixed_new()
	if cli_watch_expression(s: {lit(local(0))}, value: 0, image: true): return false
	if cli_watch_expression(s: {lit(uri(0))}, value: 0, image: false): return false
	if cli_watch_expression(s: {lit(bind(0))}, value: 0, image: false): return false
	if cli_watch_check(s: {lit(action(0))}, edit dst: dst.as_mut_slice())!=0: return false
	if cli_watch_tabs(s: {lit(sentinel)}, routes: 0, edit dst: dst.as_mut_slice())!=0: return false
	if cli_watch_check(s: {lit(routes(0))}, edit dst: dst.as_mut_slice())!=0: return false
	return cli_watch_check(s: {lit(row(40)(0))}, edit dst: dst.as_mut_slice())==-2
"""
    if module=='terminal':
        tag=row(1,'text')
        attr=row(2,'shadow')
        name=row(34,'box_shadow')
        source=tag(0)+attr(17)+name(36)
        # The prefix fits exactly, but the row name itself does not.
        limit=8+len('terminal-refused')+1+len('`shadow` on `text`: a terminal entry cannot draw `')
        value=row(9,'plain')
        missing=row(1,'text',row(2,'class',value))
        bare=row(1,'text',row(2,'class'))
        other=row(1,'text',row(2,'class',value,row(35,'',row(36,'overflow_x'))))
        tests+=rf"""
pub fn test_cli_profiles_terminal_boundaries() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,512]=fixed_new()
	let bad=cli_terminal_bad(b"auto  ")
	if bad.end!=0: return false
	if cli_terminal_check(s: {lit(row(40)(0))}, edit dst: dst.as_mut_slice())!=-2: return false
	if cli_terminal_check(s: {lit(other(0))}, edit dst: dst.as_mut_slice())!=0: return false
	if cli_terminal_check(s: {lit(missing(0))}, edit dst: dst.as_mut_slice())!=0: return false
	if cli_terminal_check(s: {lit(bare(0))}, edit dst: dst.as_mut_slice())!=0: return false
	return cli_terminal_refuse(s: {lit(source)}, tag: 0, attr: 17, row: 36, edit dst: dst.as_mut_slice().take_mut({limit}), p: 0)==CLI_PR_FULL
"""
    if module=='compile_watch':
        root=row(8,'A')
        denied=row(8,'A',row(1,'canvas'))
        styled=row(4,'Card')
        order=styled(0)+root(len(styled(0)))
        tests+=rf"""
pub fn test_cli_profiles_driver_limits() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,512]=fixed_new()
	var req: FixedArray[u32,10]=fixed_new()
	var log: FixedArray[u32,20]=fixed_new()
	let ops=b"\x18\x16\x19\x19"
	for i in 0..<4:
		log[i*5+2]=i
		log[i*5+3]=as_u32(ops[i])
	if cli_compile_watch_with_sites(session: 0, generation: 0, capture: 0, loaded: 1, history: log.as_slice(), edit request: req.as_mut_slice())!=6: return false
	if cli_watch_paths(app: b"", source: b"x", edit dst: dst.as_mut_slice().take_mut(13))!=13: return false
	if cli_watch_paths(app: b"a/", source: b"x", edit dst: dst.as_mut_slice().take_mut(17))!=17: return false
	if cli_compile_loaded_watch(s: {lit(root(0))}, component: b"A", source: b"\xff", edit dst: dst.as_mut_slice())!=-2: return false
	if cli_compile_loaded_watch(s: {lit(root(0))}, component: b"\xff", source: b"a", edit dst: dst.as_mut_slice())!=-2: return false
	if cli_compile_loaded_watch(s: {lit(denied(0))}, component: b"A", source: b"a", edit dst: dst.as_mut_slice())<=0: return false
	return cli_compile_loaded_watch(s: {lit(order)}, component: b"A", source: b"a", edit dst: dst.as_mut_slice())==0
"""
    if module=='picker':
        alt=row(1,'input',row(2,'type',row(10,'file')))
        other=row(5,'navigate',row(9,'a'))
        tests+=rf"""
pub fn test_cli_profiles_picker_edges() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,512]=fixed_new()
	var scratch: FixedArray[u32,64]=fixed_new()
	if cli_picker_file(s: {lit(alt(0))}, i: 0): return false
	if cli_picker_targets(s: {lit(other(0))}, edit dst: dst.as_mut_slice())!=0: return false
	if not cli_picker_media(b"image/a0z9"): return false
	if cli_picker_media(b"image/") or cli_picker_media(b"image/@"): return false
	if cli_picker_media(b"image/[") or cli_picker_media(b"image/:"): return false
	if cli_picker_lower(text: b"A", edit dst: dst.as_mut_slice(), p: 511)!=512 or dst[511]!=97: return false
	if cli_picker_lower(text: b"A", edit dst: dst.as_mut_slice(), p: 512)!=CLI_PR_FULL: return false
"""
        for source,m,names,n in [(row(40)(0),b'',b'',-2),(b'',row(40)(0),b'',-2),
                                 (b'',b'',bytes(3),-2),(b'',b'',bytes(4),0),
                                 (b'',b'',struct.pack('<I',1)+b'X',0),
                                 (b'',b'',struct.pack('<I',1)+b'\xff',-2),
                                 (b'',b'',struct.pack('<I',1),-2)]:
            tests+=f'\tif cli_picker_check_manifest(s: {lit(source)}, m: {lit(m)}, names: {lit(names)}, edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice())!={n}: return false\n'
        tests+='\treturn true\n'
    if module=='share':
        route=row(7,'',row(6,'/file'))
        def manifest(action):
            return row(20,'',row(24,'share_target',row(20,'',row(24,'action',row(22,action)))))(0)
        tests+=rf"""
pub fn test_cli_profiles_share_limits() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,1024]=fixed_new()
	var h: FixedArray[u32,1024]=fixed_new()
	let routes={lit(route(0))}
	let post={lit(manifest('/file'))}
	let slash={lit(manifest('/file/'))}
	if cli_share_match(s: routes, action: b"/file", edit h: h.as_mut_slice().take_mut(0))!=2: return false
	if cli_share_match(s: b"", action: b"/file", edit h: h.as_mut_slice())!=0: return false
	let no_routes=h[4]
	if cli_share_match(s: b"", action: b"/file", edit h: h.as_mut_slice().take_mut(no_routes-1))!=2: return false
	if cli_share_match(s: routes, action: b"/file", edit h: h.as_mut_slice())!=1: return false
	let required=h[4]
	if cli_share_match(s: routes, action: b"/file", edit h: h.as_mut_slice().take_mut(required-1))!=2: return false
	if cli_picker_share(s: routes, m: post, edit h: h.as_mut_slice().take_mut(required), edit dst: dst.as_mut_slice(), p: 0)!=0: return false
	if cli_picker_share(s: routes, m: post, edit h: h.as_mut_slice().take_mut(15), edit dst: dst.as_mut_slice(), p: 0)!=CLI_PR_FULL: return false
	if cli_picker_share(s: routes, m: slash, edit h: h.as_mut_slice().take_mut(required-1), edit dst: dst.as_mut_slice(), p: 0)!=CLI_PR_FULL: return false
	let at=cli_picker_share(s: routes, m: slash, edit h: h.as_mut_slice(), edit dst: dst.as_mut_slice(), p: 0)
	if at==CLI_PR_FULL or at==0: return false
	if cli_picker_share(s: routes, m: slash, edit h: h.as_mut_slice(), edit dst: dst.as_mut_slice(), p: at)!=at*2: return false
	if cli_share_match(s: routes, action: b"/file", edit h: h.as_mut_slice().take_mut(16))!=2: return false
	if not rtInit(edit h: h.as_mut_slice()): return false
	let pattern=rtStr(s: b"/:name/end", edit h: h.as_mut_slice())
	let path=rtStr(s: b"//end", edit h: h.as_mut_slice())
	let a=rtParts(path: pattern, query: false, edit h: h.as_mut_slice())
	let b=rtParts(path:, query: true, edit h: h.as_mut_slice())
	return rtLen(a: b, h: h.as_slice())==2 and not cli_share_parts(pat: a, parts: b, n: 2, h: h.as_slice())
"""
    return tests
