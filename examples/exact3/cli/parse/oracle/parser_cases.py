import json
from pathlib import Path
from struct import pack
from replay import lit

def u(n):
    return pack('<I',n)

def strings(items):
    return b''.join(u(len(s.encode()))+s.encode() for s in items)

def loan(items):
    head=u(len(items))
    data=b''
    for s in items:
        head+=u(4+4*len(items)+len(data))
        data+=strings([s])
    return head+data


def line_tests(oracle):
    cases,near=json.loads((oracle/'line.json').read_text())
    tests=[]
    for i,(args,text,spans,end,whole,without,changed) in enumerate(cases):
        n=len(spans)
        size=4+4*n
        line=u(n)+b''.join(u(size+r['start']) for r in spans)+text.encode()
        L=len(line)
        tests.extend([f'pub fn test_xcli_line_{i}() -> bool:',
                      f'\tlet args={lit(loan(args))}',f'\tvar buf: FixedArray[u8, {L}]=fixed_new()',
                      f'\tif xcli_line(args:, edit dst: buf.as_mut_slice().take_mut({L-1}))!={L}: return false',
                      f'\tif xcli_line(args:, edit dst: buf.as_mut_slice())!={L}: return false',
                      f'\tlet line=buf.as_slice()', f'\tif xcli_p_start(line:, i: {n})!=line.len: return false', f'\tif not line.eq_at(0,{lit(line)}): return false',
                      '\tvar dst: FixedArray[u32, 4]=fixed_new()',
                      f'\tif xcli_span(line:, first: {n+1}, last: 0, edit dst: dst.as_mut_slice()): return false',
                      f'\tif xcli_span(line:, first: 0, last: {n+1}, edit dst: dst.as_mut_slice()): return false',
                      '\tif xcli_span(line:, first: 0, last: 0, edit dst: dst.as_mut_slice().take_mut(3)): return false'])
        for a,b,r in [(j,j,r) for j,r in enumerate(spans+[end])]+[(0,n-1,whole)]:
            tests.append(f'\tif not xcli_span(line:, first: {a}, last: {b}, edit dst: dst.as_mut_slice()): return false')
            tests.append('\tif '+' or '.join(f'dst[{j}]!={r[k]}' for j,k in enumerate(('start','end','line','column')))+': return false')
        tests.extend(['\tvar omit: FixedArray[u32, 3]=fixed_new()', '\tomit[0]=1','\tomit[1]=3','\tomit[2]=5',
                      '\tvar result: FixedArray[u8, 256]=fixed_new()'])
        for out,d,r in [(without,3,4294967295),(changed,0,n-1)]:
            raw=strings(out)
            tests.append(f'\tif xcli_edit_line(line:, omit: omit.as_slice().take({d}), replace: {r}, text: {lit("東京")}, edit dst: result.as_mut_slice())!={len(raw)}: return false')
            tests.append(f'\tif not result.as_slice().eq_at(0,{lit(raw)}): return false')
        tests.append('\treturn true')
    for i,(word,candidates,expected) in enumerate(near):
        tests.extend([f'pub fn test_xcli_nearest_{i}() -> bool:', '\tfacets fuel',
                      '\tvar row: FixedArray[u32, 32]=fixed_new()',
                      f'\treturn xcli_nearest(word: {lit(word)}, candidates: {lit(loan(candidates))}, edit row: row.as_mut_slice())=={expected if expected is not None else -1}'])
    tests.extend(['pub fn test_xcli_nearest_short() -> bool:', '\tfacets fuel',
                  '\tvar row: FixedArray[u32, 3]=fixed_new()',
                  f'\treturn xcli_nearest(word: b"abc", candidates: {lit(loan(["abc"]))}, edit row: row.as_mut_slice())==-2'])
    return '\n'.join(tests)+'\n'

def parse_tests(oracle):
    tests=['''fn xcli_p_case(g, args, history, want: Slice[u8]) -> bool:
	facets fuel
	var buf: FixedArray[u8, 2048]=fixed_new()
	let used=xcli_line(args:, edit dst: buf.as_mut_slice())
	if used>2048: return false
	let line=buf.as_slice().take(as_u32(used))
	var t: FixedArray[u32, 1024]=fixed_new()
	var row: FixedArray[u32, 128]=fixed_new()
	var d: FixedArray[u8, 8192]=fixed_new()
	if history.len!=0:
		let need=xcli_parse(g:, line:, history: b"", edit t: t.as_mut_slice(), edit row: row.as_mut_slice(), edit d: d.as_mut_slice())
		if need<8 or d.as_slice().read_u32_le(0)!=2: return false
		if need!=as_i64(d.as_slice().read_u32_le(4))+8: return false
	let n=xcli_parse(g:, line:, history:, edit t: t.as_mut_slice(), edit row: row.as_mut_slice(), edit d: d.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and d.as_slice().eq_at(0,want)
''']
    for key in ['unit','hosts','custom','edge']:
        tests.append(f'const XCLI_P_{key.upper()}: Slice[u8]={lit((oracle/(key+".bin")).read_bytes())}')
    cases=list(map(json.loads,(oracle/'cases.jsonl').read_text().splitlines()))
    for i,(key,args,hist,expected) in enumerate(cases):
        grammar='XCLI_GRAMMAR' if key=='real' else 'XCLI_P_'+key.upper()
        tests.extend([f'pub fn test_xcli_parse_{i}() -> bool:', '\tfacets fuel',
                      f'\treturn xcli_p_case(g: {grammar}, args: {lit(loan(args))}, history: {lit(hist)}, want: {lit(expected)})'])
    for i,(word,raw) in enumerate(json.loads((oracle/'unknown.json').read_text())):
        tests.extend([f'pub fn test_xcli_unknown_{i}() -> bool:', '\tfacets fuel',
            '\tvar buf: FixedArray[u8, 256]=fixed_new()',
            f'\tlet n=xcli_line(args: {lit(loan([word]))}, edit dst: buf.as_mut_slice())',
            '\tlet line=buf.as_slice().take(as_u32(n))',
            '\tvar row: FixedArray[u32, 8]=fixed_new()',
            f'\tvar dst: FixedArray[u8, {len(raw)}]=fixed_new()',
            '\tif xcli_unknown_verb(g: XCLI_P_EDGE, line:, at: 1, edit row: row.as_mut_slice().take_mut(7), edit dst: dst.as_mut_slice())!=-1: return false',
            f'\tif xcli_unknown_verb(g: XCLI_P_EDGE, line:, at: 1, edit row: row.as_mut_slice(), edit dst: dst.as_mut_slice())!={len(raw)}: return false',
            f'\treturn dst.as_slice().eq_at(0,{lit(bytes(raw))})'])
    return '\n'.join(tests)+'\n'

def ops_tests(oracle):
    targets,sessions,fixes,lost=json.loads((oracle/'ops.json').read_text())
    tests=[]
    for i,(args,target,want) in enumerate(targets):
        tests.extend([f'pub fn test_xcli_target_{i}() -> bool:',
                      '\tvar buf: FixedArray[u8, 256]=fixed_new()',
                      f'\tlet n=xcli_line(args: {lit(loan(args))}, edit dst: buf.as_mut_slice())',
                      f'\treturn xcli_target_at(line: buf.as_slice().take(as_u32(n)), target: {lit(target or "")})=={want}'])
    def output(key,call,want):
        tests.extend([f'pub fn test_xcli_{key}() -> bool:',
                      f'\tvar buf: FixedArray[u8, {len(want)}]=fixed_new()',
                      f'\tif {call}edit dst: buf.as_mut_slice().take_mut(0))!={len(want)}: return false',
                      f'\tif {call}edit dst: buf.as_mut_slice())!={len(want)}: return false',
                      f'\treturn buf.as_slice().eq_at(0,{lit(want)})'])
    for i,(verb,want) in enumerate(sessions):
        output(f'unavailable_{i}', f'xcli_session_unavailable(verb: {lit(verb)}, ',bytes(want))
    for i,(verb,want) in enumerate(fixes):
        g=u(0)+strings([verb or ''])
        output(f'fix_{i}',f'xcli_help_fix(g: {lit(g)}, verb: {0 if verb is None else 4}, ',bytes(want))
    output('refusal','xcli_refusal(',lost.encode())
    return '\n'.join(tests)+'\n'


def edited_tests(oracle):
    tests=[]
    for i,(args,argv,text,token,span,end,without,changed) in enumerate(json.loads((oracle/'edited.json').read_text())):
        tests.extend([f'pub fn test_xcli_edited_{i}() -> bool:',
            '\tvar original: FixedArray[u8, 256]=fixed_new()',
            f'\tlet n=xcli_line(args: {lit(loan(args))}, edit dst: original.as_mut_slice())',
            '\tlet input=original.as_slice().take(as_u32(n))',
            '\tvar dst: FixedArray[u32, 4]=fixed_new()',
            f'\tlet text={lit(text)}',
            '\tif xcli_live_span(line: input, text:, first: 0, last: 0, width: 0, edit dst: dst.as_mut_slice().take_mut(3)): return false',
            '\tif xcli_live_span(line: input, text:, first: 3, last: 0, width: 0, edit dst: dst.as_mut_slice()): return false',
            '\tif xcli_live_span(line: input, text:, first: 0, last: 3, width: 0, edit dst: dst.as_mut_slice()): return false'])
        for a,b,width,r in [(1,1,len(argv[1].encode()),token),(0,2,len(argv[2].encode()),span),(4294967295,4294967295,0,end)]:
            tests.append(f'\tif not xcli_live_span(line: input, text:, first: {a}, last: {b}, width: {width}, edit dst: dst.as_mut_slice()): return false')
            tests.append('\tif '+' or '.join(f'dst[{j}]!={r[k]}' for j,k in enumerate(('start','end','line','column')))+': return false')
        tests.extend(['\tvar buf: FixedArray[u8, 256]=fixed_new()',
            f'\tlet size=xcli_live_line(argv: {lit(loan(argv))}, edit dst: buf.as_mut_slice())',
            f'\tif size!={4+4*len(argv)+len(" ".join(argv).encode())}: return false',
            '\tlet line=buf.as_slice().take(as_u32(size))',
            '\tvar omit: FixedArray[u32, 1]=fixed_new()', '\tomit[0]=1',
            '\tvar result: FixedArray[u8, 256]=fixed_new()'])
        for out,d,r in [(without,1,4294967295),(changed,0,2)]:
            raw=strings(out)
            tests.append(f'\tif xcli_edit_line(line:, omit: omit.as_slice().take({d}), replace: {r}, text: {lit("界")}, edit dst: result.as_mut_slice())!={len(raw)}: return false')
            tests.append(f'\tif not result.as_slice().eq_at(0,{lit(raw)}): return false')
        tests.append('\treturn true')
    return '\n'.join(tests)+'\n'
