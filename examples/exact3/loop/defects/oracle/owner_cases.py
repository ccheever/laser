from pathlib import Path
from replay import b,lines

def tests():
    for i,(phase,flags,code,unavailable,log,data,cleanup,row,text,words,payload,tag,error,record) in enumerate(lines("execution")):
        setup=''.join(f'\trow[{j}]={w}\n' for j,w in enumerate(row))
        checks=''.join(f'\tif words[{j}]!={w}: return false\n' for j,w in enumerate(words))
        size=len(payload.encode())
        n=len(record.encode())
        diagnostic=error or ''
        m=len(diagnostic.encode())
        def number(x):
            return f'as_i32({x&0xffffffff})'
        yield f'''pub fn test_lo_defects_execution_{i}() -> bool:
	var words:FixedArray[u64,5]=fixed_new()
	var payload:FixedArray[u8,{max(1,size)}]=fixed_new()
	let data={b(data)}
	if lo_defects_capture(phase:{phase},flags:{flags},code:{number(code)},unavailable:{number(unavailable)},log:{b(log)},check:data,cleanup:{b(cleanup)},edit words:words.as_mut_slice(),edit dst:payload.as_mut_slice())!={size}: return false
{checks}	if not payload.as_slice().eq_at(0,{b(payload)}): return false
	var row:FixedArray[u64,7]=fixed_new()
{setup}	var answer:FixedArray[u64,5]=fixed_new()
	var scratch:FixedArray[u8,512]=fixed_new()
	var reason:FixedArray[u8,{max(1,m)}]=fixed_new()
	var dst:FixedArray[u8,{n}]=fixed_new()
	if lo_defects_emit(request:{1+i%2},row:row.as_slice(),text:{b(text)},revision:b"rev",tree:b"tree",words:words.as_slice(),payload:payload.as_slice().take({size}),check:data,edit answer:answer.as_mut_slice(),edit scratch:scratch.as_mut_slice(),edit reason:reason.as_mut_slice(),edit dst:dst.as_mut_slice())!=0: return false
	if answer[1]!={m} or answer[2]!={n} or answer[3]!={tag} or answer[4]!={words[2]}: return false
	return reason.as_slice().eq_at(0,{b(diagnostic)}) and dst.as_slice().eq_at(0,{b(record)})
'''
    for case in Path('oracle/owner.lsrk').read_text().split('pub fn test_')[1:]:
        yield 'pub fn test_'+case
