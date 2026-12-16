import esm
import entry
from pathlib import Path


def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'


def cases():
    tests=[]
    for i,row in enumerate(Path('oracle/count.tsv').read_text().splitlines()):
        op,k,data,want=row.split('\t')
        if op=='read':
            call=f'web_data_count_read(name: {literal(k)}, src: {literal(data)})'
        else:
            call=f'web_data_count_run(unit: {k}, text: {literal(data)})'
        tests.append(f'pub fn test_web_data_count_{i}() -> bool:\n\treturn {call}=={want}')
    return '\n'.join(tests)+'\n'+entry.tests(literal)+esm.tests(literal)+entry.argument_tests(literal)+Path('oracle/private.lsrk').read_text()+''.join(ignored_cases())


def ignored_cases():
    for i,row in enumerate(Path('oracle/ignored.tsv').read_text().splitlines()):
        kind,value,want=row.split('\t')
        if kind=='hex':
            payload=bytes.fromhex(value)
        else:
            depth=int(value)
            # The 100,000-deep case is run through the native binding in
            # generated.rs. Keep Pilot inside its per-case fuel budget.
            if depth>1000: continue
            a,b=(b'[',b']') if kind=='array' else (b'{"k":',b'}')
            payload=a*depth+b'0'+b*depth
        line=b'{"x":'+payload+b',"id":"a","detail":"b"}'
        yield f'''pub fn test_web_data_ignored_{i}() -> bool:
	facets fuel
	var tmp: FixedArray[u8,1024]=fixed_new()
	var answer: FixedArray[u8,2]=fixed_new()
	var fields: FixedArray[u32,6]=fixed_new()
	let result=web_data_refusal(line: {literal(line.hex())}, edit scratch: tmp.as_mut_slice(), edit decoded: answer.as_mut_slice(), edit fields: fields.as_mut_slice())
	if result!={want}: return false
	if result!=0: return true
	return answer.as_slice().eq_at(0,b"ab") and fields[0]==0 and fields[1]==1 and fields[2]==1 and fields[3]==1 and fields[4]==0xffffffff
'''
