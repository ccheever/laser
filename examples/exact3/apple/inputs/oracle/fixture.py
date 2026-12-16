from audit import audit
from pathlib import Path
import re, shutil

def stage(root):
    for src in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(src,root/src.name)
    lines=(Path('fixture.lsrk').read_text()+'\n'+Path('debug.lsrk').read_text()).splitlines()
    session=Path('vendor/apple/session')
    for name in ['store','url']:
        # The location lane uses two spaces. Normalize indentation only.
        for line in (session/'vendor/location'/(name+'.lsrk')).read_text().splitlines():
            lines.append(re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),line))
    lines.extend((session/'policy.lsrk').read_text().splitlines())
    lines.extend(Path('location.lsrk').read_text().splitlines())
    api=Path('vendor/engine/api')
    lines.append('from "number.lsrk" import base_display')
    # Arrival shares the clock validator. The rest of the clock codec
    # has its own imports and is not part of the worker interface.
    clock=(api/'clock.lsrk').read_text()
    lines.extend(re.search(r'^fn ea_reading\(.*\n(?:\t.*\n)+',clock,re.M)[0].splitlines())
    for name in ['types','model','scene','arrival']:
        lines.extend((api/(name+'.lsrk')).read_text().splitlines())
    for name in ['capacity','state','mailbox']:
        lines.extend(Path('vendor/engine/worker',name+'.lsrk').read_text().splitlines())
    bindings=(api/'bindings.lsrk').read_text()
    links=Path('vendor/apple/links.lsrk').read_text()
    lines.extend(links[links.index('@export_abi'):links.index('@export_abi\npub fn apple_links_grid')].splitlines())
    lines.extend(re.search(r'@export_abi\npub fn ea_scroll\(.*?(?=\n\n)',bindings,re.S)[0].splitlines())
    imports={}
    body=[]
    for line in lines:
        if line.startswith('from '):
            module,names=line.split(' import ')
            imports.setdefault(module,[]).extend(names.split(', '))
        else: body.append(line)
    headers=[m+' import '+', '.join(names) for m,names in imports.items()]
    (root/'fixture.lsrk').write_text(audit('\n'.join(headers+body)+'\n'))

def build(root,laser,run):
    stage(root)
    result=run(laser,'build',root/'fixture.lsrk','--release','--lean','--emit-abi',root/'fixture_abi',
               '--static-lib',root/'libfixture.a')
    a,b=map(int,re.search(r'LEAN (\d+)/(\d+)',result).groups())
    return dict(approved=a,total=b,residual=b-a)

def literal(value):
    if value=='-': return 'b""'
    return 'b"'+''.join('\\x'+value[i:i+2] for i in range(0,len(value),2))+'"'

def cases():
    result='''pub fn test_ai_terminal_status() -> bool:
	return not ai_bad_event(15) and ai_bad_event(16) and ai_bad_event(17)
'''
    for i,line in enumerate(Path('oracle/fixture.tsv').read_text().splitlines()):
        src,count,*fields=line.split()
        n=len(src)//2
        body=['facets fuel',f'var data: FixedArray[u8,{n}]=fixed_new()',
              f'var rows: FixedArray[u32,{n+6}]=fixed_new()',
              f'let count=ai_fixture(s: {literal(src)}, edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice())',
              f'if count!={count}: return false']
        for j,field in enumerate(fields):
            body.append(f'if rows[{2*j+1}]!={len(field)//2}: return false')
            body.append(f'if not data.as_slice().eq_at(rows[{2*j}],{literal(field)}): return false')
        result+=f'pub fn test_ai_fixture_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n\treturn true\n'
    for i,line in enumerate(Path('oracle/debug.tsv').read_text().splitlines()):
        ticket,session,generation,owner,kind,forced,text,ends,body,expected=line.split()
        offsets=ends.split(',')
        n=len(expected)//2
        r=['facets fuel',f'var dst: FixedArray[u8,{n}]=fixed_new()',f'var ends: FixedArray[u32,{len(offsets)}]=fixed_new()']
        for j,offset in enumerate(offsets): r.append(f'ends[{j}]={offset}')
        call=f'ai_debug(ticket: {ticket}, session: {session}, generation: {generation}, owner: {owner}, kind: {kind}, forced: {forced}, text: {literal(text)}, ends: ends.as_slice(), body: {literal(body)}, edit dst: dst.as_mut_slice()'
        r.append(f'if {call}.take_mut({n-1}))!=-1: return false')
        r.append(f'if {call})!={n}: return false')
        r.append(f'return dst.as_slice().eq_at(0,{literal(expected)})')
        result+=f'pub fn test_ai_debug_{i}() -> bool:\n\t'+'\n\t'.join(r)+'\n'
    return result+Path('oracle/limits.lsrk').read_text()+'''pub fn test_ai_key_span() -> bool:
	if ai_fixture_key(data: b"prefix", start: 0, size: 6)!=0: return false
	if ai_fixture_key(data: b"prefix", start: 1, size: 6)!=6: return false
	if ai_fixture_key(data: b"body", start: 4, size: 0)!=6: return false
	if ai_fixture_key(data: b"body", start: 5, size: 0)!=6: return false
	return ai_fixture_key(data: b"xmethod", start: 1, size: 6)==2
pub fn test_ai_location() -> bool:
	facets fuel
	var words: FixedArray[u32,256]=fixed_new()
	if ai_location(edit words: words.as_mut_slice(), raw: b"\\xff")!=-1: return false
	if ai_location(edit words: words.as_mut_slice().take_mut(31), raw: b"x")!=0: return false
	if ai_location(edit words: words.as_mut_slice().take_mut(32), raw: b"x")!=0: return false
	let root=ai_location(edit words: words.as_mut_slice(), raw: b"")
	if root<=0 or words[as_u32(root)]!=1 or words[as_u32(root)+1]!=47: return false
	let path=ai_location(edit words: words.as_mut_slice(), raw: b"exact3:///x")
	if path<=0 or words[as_u32(path)]!=2 or words[as_u32(path)+2]!=120: return false
	let http=ai_location(edit words: words.as_mut_slice(), raw: b"HtTpS://a")
	return http>0 and words[as_u32(http)]==9 and words[as_u32(http)+1]==72
pub fn test_ai_debug_packet() -> bool:
	facets fuel
	var ends: FixedArray[u32,4]=fixed_new()
	var packet: FixedArray[u8,256]=fixed_new()
	ends[0]=1
	ends[1]=1
	ends[2]=1
	ends[3]=1
	if ai_debug(ticket: 1, session: 2, generation: 3, owner: 4, kind: 0, forced: false, text: b"a", ends: ends.as_slice().take(1), body: b"", edit dst: packet.as_mut_slice())!=-2: return false
	if ai_debug(ticket: 1, session: 2, generation: 3, owner: 4, kind: 0, forced: false, text: b"a", ends: ends.as_slice().take(4), body: b"", edit dst: packet.as_mut_slice())!=-2: return false
	ends[1]=0
	if ai_debug(ticket: 1, session: 2, generation: 3, owner: 4, kind: 0, forced: false, text: b"a", ends: ends.as_slice().take(3), body: b"", edit dst: packet.as_mut_slice())!=-2: return false
	ends[1]=2
	if ai_debug(ticket: 1, session: 2, generation: 3, owner: 4, kind: 0, forced: false, text: b"a", ends: ends.as_slice().take(3), body: b"", edit dst: packet.as_mut_slice())!=-2: return false
	ends[1]=1
	if ai_debug(ticket: 1, session: 2, generation: 3, owner: 4, kind: 0, forced: false, text: b"a", ends: ends.as_slice().take(3), body: b"", edit dst: packet.as_mut_slice())<1: return false
	return ai_debug(ticket: 1, session: 2, generation: 3, owner: 4, kind: 4, forced: false, text: b"a", ends: ends.as_slice().take(3), body: b"", edit dst: packet.as_mut_slice())==-2
pub fn test_ai_archive_selection() -> bool:
	if apple_links_create(deferred: true)!=0 or apple_links_create(deferred: false)!=1: return false
	let seek=apple_links_select(flags: 1, action: 6, preferences: false)
	return seek==561 and apple_links_select(flags: seek, action: 5, preferences: false)==529
pub fn test_ai_scroll_header() -> bool:
	facets fuel
	var header: FixedArray[u64,10]=fixed_new()
	var text: FixedArray[u8,701]=fixed_new()
	if ea_scroll(session: 77, generation: 5, revision: 2, node: 9, node_generation: 4, offset: f64_to_bits(60.0), maximum: f64_to_bits(90.0), completed: true, edit value: text.as_mut_slice(), edit header: header.as_mut_slice())!=EA_ACCEPTED: return false
	if header[0]!=77 or header[1]!=2 or header[2]!=5 or header[3]!=9 or header[4]!=4: return false
	if header[5]!=0 or header[6]!=3 or header[7]!=3 or header[8]!=0 or header[9]!=5: return false
	if not text.as_slice().eq_at(0,b"60/90"): return false
	if ea_scroll(session: 77, generation: 5, revision: 2, node: 9, node_generation: 4, offset: f64_to_bits(0.0), maximum: f64_to_bits(90.0), completed: false, edit value: text.as_mut_slice(), edit header: header.as_mut_slice())!=EA_ACCEPTED: return false
	return header[7]==1 and header[9]==4 and text.as_slice().eq_at(0,b"0/90")
pub fn test_ai_need_space() -> bool:
	facets fuel
	var data: FixedArray[u8,4]=fixed_new()
	var rows: FixedArray[u32,5]=fixed_new()
	if ai_fixture(s: b"[{}]", edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice())!=-1: return false
	return ai_fixture(s: b"[]", edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice().take_mut(1))==-1
'''

def replay(root,laser,run,mutating=False,wasm_available=True):
    stage(root)
    src=root/'fixture_cases.lsrk'
    tests=cases()+Path('oracle/policy_cases.lsrk').read_text()
    src.write_text(audit((root/'fixture.lsrk').read_text()+'\n'+tests))
    n=tests.count('pub fn test_')
    if not mutating:
        from audit import parity
        parity(run,laser,src,n)
    if not wasm_available:
        return dict(three_arm=n,wasm=None)
    wasm=root/'fixture.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--dev' if mutating else '--release','-o',wasm)
    count=int(run('node','oracle/wasm.js',wasm).split()[0])
    assert count==n
    return dict(three_arm=n,wasm=count)

def prepare(tree,root):
    src=(tree/'apple/inputs/worker_carrier.rs').read_text()
    (root/'parse.rs').write_text(re.search(r'fn parse_fixture_rows.*?\n}',src,re.S)[0])
    shutil.copyfile('oracle/fixture.rs',root/'query.rs')
    shutil.copyfile('oracle/debug.rs',root/'debug.rs')
    expr=re.search(r'let value = (serde_json::json!.*?\.to_string\(\));',src,re.S)[1]
    (root/'debug_expression.rs').write_text(expr.replace("w.capability.info","w.info"))

def compare(tree,root,run,flags,libs):
    prepare(tree,root)
    run('rustc','--extern','exact_model='+libs['exact_model'],'--edition=2021','--cfg','linked','-O',root/'query.rs','-L',root,
        '-lstatic=fixture','-lstatic=inputs',*flags,'--extern','serde_json='+libs['serde_json'],
        '--extern','exact_apple_session='+libs['exact_apple_session'],
        '--extern','exact_engine_api='+libs['exact_engine_api'],'--extern','exact_loader='+libs['exact_loader'],
        '-o',root/'query')
    assert run(root/'query','debug')==Path('oracle/debug.tsv').read_text()
    assert run(root/'query','0')==Path('oracle/fixture.tsv').read_text()
    total,valid,offsets=map(int,run(root/'query','1000000').split())
    assert total>=1000000 and offsets>=1000000
    return dict(documents=total,accepted=valid,field=offsets,image=offsets,location=offsets)
