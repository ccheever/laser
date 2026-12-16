import json, gzip
from pathlib import Path
def read(data):
    return [json.loads(line) for line in data.decode().split('\n') if line]
def lit(buf):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in buf)+'"'
def tests(cases):
    for i,(label,mode,p,ok,out) in enumerate(cases):
        want=bytes([1-ok])+out.encode()
        entry={16:'module_rust',17:'typescript',18:'rust',19:'rust_json',20:'typescript_exporting',21:'emit_invalid'}.get(mode,'rust_with_options')
        flags=f'flags: {mode}, ' if mode<16 else ''
        if mode in (17,20): flags="edit tape: tape.as_mut_slice(), "
        call=f'cli_{entry}(p: input, {flags}edit dst: '
        # The public ABI consumes the writer status. Also check the
        # internal success bit, which a caller might otherwise ignore.
        refusal=''
        if mode<16 and not ok:
            refusal=f'''
	var w=CliEmitWriter(pos: 1, status: 0)
	let options=CliRustOptions(value_crate: {mode&1}, emit_value: {(mode>>1)&1}, emit_sources: {(mode>>2)&1}, emit_json: {(mode>>3)&1})
	if cli_emit_rust(p: input, edit w:, edit dst: buffer.as_mut_slice(), opts: options): return false
	if w.status!=1 or w.pos!=expected.len: return false'''
        yield f'''
pub fn test_cli_emit_{i}() -> bool:
	facets fuel
	let input={lit(p)}
	let expected={lit(want)}
	var tape: FixedArray[u32,{max(len(p),1)}]=fixed_new()
	var buffer: FixedArray[u8,{len(want)}]=fixed_new()
	if {call}buffer.as_mut_slice())!=as_i64(expected.len): return false
	if not buffer.as_slice().eq_at(0,expected): return false{refusal}
	return {call}buffer.as_mut_slice().take_mut({len(want)-1}))==-1
'''
if __name__=='__main__':
    import sys
    w=Path(sys.argv[1])
    cases=read((w/'emit/cases.jsonl').read_bytes())
    (w/'replay.lsrk').write_text((w/'all.lsrk').read_text()+''.join(tests(cases)))

def invalid(cases):
    """Reject a bad ID at the end of each loan before following it."""
    import struct
    count=0
    for table,columns in {
        0:[(0,-1),(1,-1)],1:[(0,-2),(1,1),(2,-1),(3,-1),(4,0)],
        2:[(0,0),(1,1)],3:[(0,0),(1,-1),(2,-1),(3,1)],4:[(0,1)],
        5:[(0,3),(1,0),(2,0),(3,-2),(4,-2),(5,0)],6:[(0,3)],7:[(0,0)],
        8:[(0,0),(1,0)],9:[(0,-1),(1,-1)],10:[(0,0)],11:[(0,0)]
    }.items():
        available=[bytes(p) for _,m,p,_,_ in cases if m!=21 and struct.unpack_from('<I',bytes(p),8*table+4)[0]]
        if not available: continue
        p=min(available,key=len)
        at=struct.unpack_from('<I',p,8*table)[0]
        for col,ref in columns:
            value=struct.unpack_from('<I',p,ref*8+4)[0] if ref>=0 else (len(p)+1 if ref==-1 else (7 if table==1 else 2))
            bad=bytearray(p)
            struct.pack_into('<I',bad,at+4*col,value)
            yield f'''
pub fn test_cli_emit_table_{table}_{col}() -> bool:
	facets fuel
	return not cli_emit_valid({lit(bad)})
'''

def diagnostics():
    for i,line in enumerate(Path('oracle/errors.tsv').read_text().splitlines()):
        payload,expected=line.split('\t',1)
        yield ['plan_error_'+str(i),21,list(bytes.fromhex(payload)),0,expected]


def replay_tests(cases):
    code=''
    code+=Path('oracle/protocol.lsrk').read_text()
    code+=documentation()
    code+=''.join(tests(cases))+''.join(invalid(cases))
    for i,row in enumerate(Path('oracle/fields.tsv').read_text().splitlines()):
        s,want=row.split('\t')
        code+=f'''
pub fn test_cli_emit_field_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,64]=fixed_new()
	if cli_emit_name(s: b"{s}", field: true, edit dst: dst.as_mut_slice())!={len(want)}: return false
	return dst.as_slice().eq_at(0,b"{want}")
'''
    return code+dictionary_test(cases)


def dictionary_test(cases):
    """Reuse the real module projection. An unrelated extension cannot opt in."""
    import struct
    p=next(bytes(p) for label,mode,p,ok,_ in cases if label=='module_options'
           and mode==16 and ok and b'"options":["myKey"]' in bytes(p))
    word=lambda at: struct.unpack_from('<I',p,at)[0]
    start=word(96)
    strings=[]
    for i in range(word(4)):
        row=word(0)+8*i
        pos=start+word(row)
        strings.append(p[pos:pos+word(row+4)])
    shape=strings.index(b'Upload')
    key=strings.index(b'myKey')
    extension=strings.index(b'example')
    other=strings.index(b'myCall')
    return f'''
pub fn test_cli_emit_dictionary_scope() -> bool:
	facets fuel
	let p={lit(p)}
	var w=CliEmitWriter(pos: 1, status: 0)
	if not cli_emit_dictionary(p:, edit w:, extension: {extension}, shape: {shape}, id: {key}): return false
	if cli_emit_dictionary(p:, edit w:, extension: {other}, shape: {shape}, id: {key}): return false
	if w.status!=0: return false
	let m=cli_emit_module(p:, i: 0)
	var dst: FixedArray[u8,80]=fixed_new()
	if not cli_emit_answer(p:, edit w:, edit dst: dst.as_mut_slice(), m:): return false
	let answer=b"::exact_data::modules::serde_json::Value"
	if w.pos!=answer.len+1 or not dst.as_slice().eq_at(1,answer): return false
	w.pos=1
	if cli_emit_answer(p:, edit w:, edit dst: dst.as_mut_slice().take_mut(answer.len), m:): return false
	return w.status==-1
'''

def documentation():
    # Read both fixture files and the actual sixteen Rust string literals.
    # The emitter library itself is built independently of this test.
    import os,re
    tree=Path(os.environ['RUST_TREE'])
    case=(tree/'contract/cli/tests/it/typescript.rs').read_text().split('fn compress_image_is_declared_as_the_docs_give_it() {',1)[1].split('\n}',1)[0]
    literals=r'"(?:[^"\\]|\\.)*"'
    lines=re.findall(literals,case.split('for line in [',1)[1].split('] {',1)[0])
    denied=re.findall(r'!declared\.contains\(('+literals+r')\)',case)
    docs=re.findall(r'reference\.contains\(('+literals+r')\)',case)
    assert (len(lines),len(denied),len(docs))==(13,1,2)
    declaration=lit((tree/'data/storage.d.ts').read_bytes())
    reference=lit((tree/'contract/reference/docs/reference.md').read_bytes())
    code=f'''
fn cli_test_contains(text, needle: Slice[u8]) -> bool:
	facets fuel
	if text.len<needle.len: return false
	for i in 0..<(text.len-needle.len+1):
		if text[i]==needle[0] and text.eq_at(i,needle): return true
	return false

pub fn test_cli_emit_storage_docs() -> bool:
	facets fuel
	let declared={declaration}
	let reference={reference}
'''
    for key,values,negation in [('declared',lines,'not '),('declared',denied,''),('reference',docs,'not ')]:
        for value in values:
            needle=lit(json.loads(value).encode())
            code+=f'\tif {negation}cli_test_contains(text: {key}, needle: {needle}): return false\n'
    return code+'\treturn true\n'
