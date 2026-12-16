"""Portable replay. The lead also imports replay() in the joined session."""
import json
from pathlib import Path


def lit(data):
    return 'b"'+''.join(f'\\x{v:02x}' for v in data)+'"'


def flag(b):
    return str(b).lower()


def history():
    rows = [json.loads(s) for s in Path('oracle/history.jsonl').read_text().splitlines()]
    length = sum(isinstance(r[3],str) for r in rows if len(r)==6)
    s = f"""
pub fn test_ses_select_history() -> bool:
	var data: FixedArray[SesSelectEdit,{length}]=fixed_new()
	var dst: FixedArray[u64,2]=fixed_new()
	var prior: u64=0
"""
    for i,(turn,serial,ticket,mount,graph,digest) in enumerate(rows[:length]):
        s+=f"""	data[{i}]=ses_select_history(prior:,turn: {turn},serial: {serial},identity: {ticket},mount: {lit(bytes.fromhex(mount))},graph: b"graph",has_graph: {flag(graph)})
	prior=data[{i}].digest
	if prior!={digest} or data[{i}].point.identity!={ticket}: return false
"""
    for row in rows[length:]:
        if len(row)==3:
            n,count,held=row
            s+=f"""	if ses_select_truncate(edit rows: data.as_mut_slice(),count: {n})!={count}: return false
	if (ses_select_current(rows: data.as_slice(),count: {count})!=0)!={flag(held)}: return false
"""
            continue
        t,a,b,membership,n,checkpoint=row
        turn,d=checkpoint.split('.')
        s+=f'\tif ses_select_before(rows: data.as_slice(),turn: {t},serial: {a})!={b}: return false\n'
        yes = [j for j,v in enumerate(membership) if v]
        s+=f"""	for j in 0..<{len(membership)}:
		if ses_select_includes(rows: data.as_slice(),turn: {t},serial: {a},count: j)!=(j>={min(yes)} and j<={max(yes)}): return false
	if not ses_select_checkpoint(rows: data.as_slice(),turns: 12,digest: {83*(n%2)},count: {n},edit dst: dst.as_mut_slice()): return false
	if dst[0]!={turn} or dst[1]!=0x{d}: return false
"""
    s+=f"""	if ses_select_len(data.as_slice())!={length}: return false
	for i in 0..<{length}:
		if data[i].point.identity!=0 or data[i].point.turn!=0 or data[i].point.serial!=0 or data[i].digest!=0: return false
	if ses_select_checkpoint(rows: data.as_slice(),turns: 0,digest: 0,count: {length+1},edit dst: dst.as_mut_slice()): return false
	if ses_select_checkpoint(rows: data.as_slice(),turns: 0xffffffffffffffff,digest: 0,count: 1,edit dst: dst.as_mut_slice()): return false
	if not ses_select_checkpoint(rows: data.as_slice(),turns: 0xfffffffffffffffe,digest: 0,count: 1,edit dst: dst.as_mut_slice()): return false
	if dst[0]!=0xffffffffffffffff: return false
	var small: FixedArray[u64,1]=fixed_new()
	return not ses_select_checkpoint(rows: data.as_slice(),turns: 0,digest: 0,count: 0,edit dst: small.as_mut_slice())
"""
    return s


def replay():
    return history()+mounts()+Path("oracle/reply_test.lsrk").read_text()+Path("oracle/style_extra.lsrk").read_text()+''.join(p.read_text() for p in sorted(Path("oracle").glob("*_vectors.lsrk")))+Path("oracle/scan_test.lsrk").read_text()+Path("oracle/board_test.lsrk").read_text()


def mounts():
    import struct
    def word(n): return struct.pack('<I',n)
    def field(s): return word(len(s))+s
    result='''
pub fn test_ses_selection_mount() -> bool:
	var dst: FixedArray[u8,512]=fixed_new()
'''
    rows=Path('oracle/history.jsonl').read_text().splitlines()
    for i,line in enumerate(rows):
        row=json.loads(line)
        if len(row)!=6 or not isinstance(row[3],str): break
        want=bytes.fromhex(row[3])
        packed=b''
        if row[2]:
            packed=field(b'app.contract')+word(i)+word(90)+field(b'a')+word(1)+field('é'.encode())
            packed+=bytes([0,int(i%2==0)])+(word(0) if i%2==0 else b'')+bytes([0,0])
        result+=f'''	for j in 0..<{len(want)}: dst[j]=0
	if ses_select_mount(src: {lit(packed)},edit dst: dst.as_mut_slice().take_mut({len(want)}))!={len(want)}: return false
	if not dst.as_slice().eq_at(0,{lit(want)}): return false
	if ses_select_mount(src: {lit(packed)},edit dst: dst.as_mut_slice().take_mut({len(want)-1}))!=-1: return false
'''
    return result+'''	if ses_select_mount(src: b"bad",edit dst: dst.as_mut_slice().take_mut(5))!=-1: return false
	return ses_select_mount(src: b"bad",edit dst: dst.as_mut_slice().take_mut(6))==-2
'''
