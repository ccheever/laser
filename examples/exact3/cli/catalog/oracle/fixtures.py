"""Check the full diagnostic archive and replay command lines through K."""
import json
from parser_cases import loan
from replay import lit


def fixtures(oracle, report):
    ids,rows=json.loads((oracle/'fixtures.json').read_bytes())
    raw=(oracle/'explain.bin').read_bytes()
    details={}
    for args,target,offset,size in json.loads((oracle/'explain.json').read_bytes()):
        if not target or raw[offset]!=0:
            continue
        n=int.from_bytes(raw[offset+4:offset+8],'little')
        detail=json.loads(raw[offset+8:offset+8+n])['entries'][0]
        if detail['layer']=='cli':
            assert detail['id']==target
            details[target]=detail
    assert ids==list(details)
    commands=[]
    special=[]
    for name,entry in details.items():
        for key,phase in [('failing','input'),('repaired','repaired')]:
            files={f['path']:f['text'] for f in entry[key] or []}
            if 'command' in files:
                for line in files['command'].strip().splitlines():
                    commands.append([name,phase,line.split()[1:]])
            elif phase=='input':
                kind,=files.keys() & {'panic','argv','output-error','missing-sdk','signing-unavailable'}
                special.append(kind)
                if kind=='missing-sdk': commands.append([name,phase,['build','android','--json']])
                if kind=='signing-unavailable': commands.append([name,phase,['build','ios']])
    assert commands==[row[:3] for row in rows]
    report['fixtures']=dict(ids=ids,commands=len(rows),special=special)
    tests=['''fn xcli_catalog_parse_case(args, history, want: Slice[u8]) -> bool:
	facets fuel
	var buf: FixedArray[u8, 2048]=fixed_new()
	let used=xcli_line(args:, edit dst: buf.as_mut_slice())
	if used>2048: return false
	let line=buf.as_slice().take(as_u32(used))
	var t: FixedArray[u32, 1024]=fixed_new()
	var row: FixedArray[u32, 128]=fixed_new()
	var d: FixedArray[u8, 8192]=fixed_new()
	let n=xcli_parse(g: XCLI_GRAMMAR, line:, history:, edit t: t.as_mut_slice(), edit row: row.as_mut_slice(), edit d: d.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and d.as_slice().eq_at(0,want)
''']
    for i,(_,_,args,hist,want) in enumerate(rows):
        tests.extend([f'pub fn test_xcli_catalog_fixture_{i}() -> bool:', '\tfacets fuel',
                      f'\treturn xcli_catalog_parse_case(args: {lit(loan(args))}, history: {lit(hist)}, want: {lit(want)})'])
    return '\n'.join(tests)+'\n'
