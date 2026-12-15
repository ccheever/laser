from pathlib import Path

def lit(h):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def reasons():
    code=''
    for i,line in enumerate(Path("oracle/reasons.tsv").read_text().splitlines()):
        k,f,c,s,name,d,a,retry,msg=line.split('\t')
        cap=(len(name)+len(d)+len(a))//2+160
        code+=f'''pub fn test_ost_why_{i}() -> bool:
	if ost_retry(kind: {k}, family: {f}, code: {c}, cause: {s})!={retry}: return false
	var dst: FixedArray[u8, {cap}]=fixed_new()
	let n=ost_message(kind: {k}, family: {f}, code: {c}, name: {lit(name)}, detail: {lit(d)}, app: {lit(a)}, edit dst: dst.as_mut_slice())
	if n!={len(msg)//2}: return false
	return dst.as_slice().eq_at(0, {lit(msg)})
'''
    return code + '''pub fn test_ost_bad_text() -> bool:
	var d: FixedArray[u8, 161]=fixed_new()
	if ost_message(kind: 0, family: 0, code: 0, name: b"", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 13, family: 0, code: 0, name: b"", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"\\xff", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"", detail: b"\\xff", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"", detail: b"", app: b"\\xff", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"aa", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	return d[0]==0 and ost_decode(true)==305 and ost_decode(false)==1
'''
