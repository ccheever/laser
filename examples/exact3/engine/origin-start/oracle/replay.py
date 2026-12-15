from pathlib import Path

def lit(h):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def reasons():
    code=''
    for i,line in enumerate(Path("oracle/reasons.tsv").read_text().splitlines()):
        k,f,c,s,name,d,a,retry,msg=line.split('\t')
        cap=len(msg)//2
        code+=f'''pub fn test_ost_why_{i}() -> bool:
	if ost_retry(kind: {k}, family: {f}, code: {c}, cause: {s})!={retry}: return false
	var dst: FixedArray[u8, {cap}]=fixed_new()
	let n=ost_message(kind: {k}, family: {f}, code: {c}, name: {lit(name)}, detail: {lit(d)}, app: {lit(a)}, edit dst: dst.as_mut_slice())
	if n!={len(msg)//2}: return false
	return dst.as_slice().eq_at(0, {lit(msg)})
'''
    for family,tag in [(1,8),(2,305)]:
        msg="the collection `x` is kept under the app's id, and the app states none"
        code+=f"""pub fn test_ost_wrong_family_{family}() -> bool:
	var d: FixedArray[u8, 160]=fixed_new()
	if ost_message(kind: 2, family: {family}, code: {tag}, name: b"x", detail: b"WRONG", app: b"", edit dst: d.as_mut_slice())!={len(msg)}: return false
	return d.as_slice().eq_at(0, {lit(msg.encode().hex())})
"""
    return code + '''pub fn test_ost_bad_text() -> bool:
	var d: FixedArray[u8, 161]=fixed_new()
	var short: FixedArray[u8, 1]=fixed_new()
	if ost_message(kind: 0, family: 0, code: 0, name: b"", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 13, family: 0, code: 0, name: b"", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"\\xff", detail: b"", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"", detail: b"\\xff", app: b"", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"", detail: b"", app: b"\\xff", edit dst: d.as_mut_slice())!=0: return false
	if ost_message(kind: 9, family: 0, code: 0, name: b"aa", detail: b"", app: b"", edit dst: short.as_mut_slice())!=0: return false
	return short[0]==0 and d[0]==0 and ost_decode(true)==305 and ost_decode(false)==1
'''

def state():
    code=Path("oracle/private.lsrk").read_text()
    names="v before after posted left refused unsaved final_count unconfirmed unstored cancelled".split()
    for row in Path("oracle/state.tsv").read_text().splitlines():
        *values,seen=row.split()
        args=', '.join(f"{k}: {v}" for k,v in zip(names,values))
        code+=f'pub fn test_ost_verdict_{values[0]}() -> bool:\n\treturn ost_state_case({args}, seen: b"{seen}")\n'
    return code

def cases():
    code=Path('oracle/start.lsrk').read_text()
    paged=False
    for i,row in enumerate(Path("oracle/cases.txt").read_text().splitlines()):
        key,*args=row.split()
        if key=="paged":
            paged=True
        if key=="admit":
            account,empty,absolute,partition,projected,writer,pages,selected,catalog,ns,expect=map(int,args)
            vals=[account,empty,absolute,partition,projected,writer,pages]
            names="account empty absolute partition projected writer pages".split()
            data=', '.join(f'{name}: {str(bool(v)).lower()}' for name,v in zip(names,vals))
            sec,nano=divmod(ns,1000000000)
            code+=f'''pub fn test_ost_admit_{i}() -> bool:
	if not ost_time(seconds: {sec}, nanos: {nano}, bound: {sec}, fraction: {nano}): return false
	return ost_admission_case({data}, selection: {selected}, catalog: {catalog}, paged: {str(paged).lower()}, expect: {expect})
'''
            paged=False
        if key=="decode":
            product,why=args
            code+=f'pub fn test_ost_decode_{i}() -> bool:\n\treturn ost_decode({str(product=="1").lower()})=={why}\n'
    for account,text in [('true',"it declares no account partition, and an account\'s directory holds only an account\'s collection"),('false','the engine was opened before its start')]:
        n=len(text)
        code+=f'''pub fn test_ost_reason_{account}() -> bool:
	var d: FixedArray[u8, {n}]=fixed_new()
	var short: FixedArray[u8, {n-1}]=fixed_new()
	if ost_reason(account: {account}, edit dst: short.as_mut_slice())!=0: return false
	if ost_reason(account: {account}, edit dst: d.as_mut_slice())!={n}: return false
	return d.as_slice().eq_at(0, b"{text}")
'''
    return code

def paths():
    code = ''
    for i,row in enumerate((Path("oracle/vectors.tsv")).read_text().splitlines()):
        kind,b,k,v = row.split('\t')
        n = {'relative':10,'key':11}.get(v,len(v)//2)
        size = n if n>11 else 100
        code+=f'''pub fn test_ost_{i}() -> bool:
	var d: FixedArray[u8, {size}]=fixed_new()
	let n=ost_path(base: {lit(b)}, key: {lit(k)}, edit dst: d.as_mut_slice())
	if n!={n}: return false
'''
        if n>11: code+=f'	return d.as_slice().eq_at(0, {lit(v)})\n'
        else: code+='	return d[0]==0\n'
    return code+'''pub fn test_ost_short() -> bool:
	var d: FixedArray[u8, 80]=fixed_new()
	let n=ost_path(base: b"/", key: b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", edit dst: d.as_mut_slice())
	if n!=2 or d[0]!=0: return false
	var short: FixedArray[u8, 82]=fixed_new()
	let m=ost_path(base: b"/x", key: b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", edit dst: short.as_mut_slice())
	return m==2 and short[0]==0
'''
