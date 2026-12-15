"""Turn Rust decoder observations into direct K calls, preserving diagnostics."""
import json
from pathlib import Path
import re
import struct
from source import source

NONE=(1<<32)-1
tags=('Ok Truncated BadMagic DeriveOrder WrongEntry WrongSurface UnsupportedVersion '
      'FormatDigestMismatch UnadmittedTable TableDigestMismatch BadCount BadUtf8 '
      'TrailingBytes UnknownEnum BadReference BadCode UnknownValueTag NonFiniteValue '
      'ValueTooDeep RegionArms ArmOwner TimerWait ZeroInterval FrameTimer MutationSlotOwned '
      'MutationSlotType FaceWeight FaceStretch FaceSource DuplicateFace StackMembers '
      'StackMember GenericStacks TooManyStacks SiteTooDeep TypeCycle').split()

def read(root):
    for group in ('format','query','list_maxima'):
        for p in sorted((root/group).glob('*.bin')):
            data=p.read_bytes()
            i=0
            while i<len(data):
                kind=data[i]
                mask=int.from_bytes(data[i+1:i+17],'little')
                i+=17
                fields=[]
                for _ in range(3):
                    n=int.from_bytes(data[i:i+4],'little')
                    i+=4
                    fields.append(data[i:i+n])
                    i+=n
                if kind in (0,1,2,3,11):
                    raw,encoded,error=fields
                    assert (not error and encoded==raw) or (error and not encoded)
                    mode={3:1,11:2}.get(kind,0)
                    yield mode,kind==1,mask,b'snapshot' if kind==11 else b'',raw,error.decode()
            assert i==len(data)

def expected(schema,raw,error):
    table=row=field=NONE
    x=y=code=pc=name=value=0
    tables={t['name']:i for i,t in enumerate(schema['tables'])}
    fields={t['name']:[f['name'] for f in t['fields']] for t in schema['tables']}
    tables.update(header=NONE,directory=NONE-1)
    fields['header']=[f['name'] for f in schema['header']]+['ext_features','compiler_identity','pool_mask']
    fields['directory']=['table_id']
    fields['resource_pages']+=['args','gate']
    fields['list_maxima']+=['count']
    kind=error.split('(')[0].split(' {')[0] or 'Ok'
    nums=list(map(int,re.findall(r'\b[0-9]+\b',error)))
    labels=re.findall(r'"([^"]*)"',error)
    if kind=='Truncated' or kind=='FormatDigestMismatch':
        x,y=nums
    elif kind=='TableDigestMismatch':
        table=tables[labels[0]]
        x,y=nums
    elif kind in ('BadCount','TrailingBytes','UnsupportedVersion'):
        x,=nums
    elif kind=='WrongSurface':
        plan,host=labels
        y=int(host=='terminal')
        # An absent gui spelling is the default.
        if plan.encode() in raw:
            x=(len(plan)<<32)|raw.index(plan.encode())
        else:
            assert plan=='gui'
    elif kind=='UnadmittedTable':
        x,=nums
        table=x
        assert tables.get(labels[0],x)==x
    elif kind=='DeriveOrder':
        row,x=nums
    elif kind=='SiteTooDeep':
        table=tables[labels[0]]
        row,=nums
    elif kind in ('TimerWait','ZeroInterval','FrameTimer','ArmOwner','StackMember','FaceStretch','TypeCycle'):
        row,=nums
    elif kind=='RegionArms':
        row,y=nums
        label=re.search(r'kind: (\w+)',error)[1]
        x=schema['enums']['RegionKind'].index(label.lower())
    elif kind=='DuplicateFace':
        row,x,y=nums
        field=int('italic: true' in error)
    elif kind in ('MutationSlotType','MutationSlotOwned','FaceWeight'):
        row,x=nums
    elif kind in ('BadReference','UnknownEnum','BadCode'):
        table=tables[labels[0]]
        field=fields[labels[0]].index(labels[1])
        if kind=='UnknownEnum':
            x,=nums
        elif kind=='BadReference':
            row,=nums
        elif 'BadJump' in error:
            row,pc,value=nums
            code=8
        elif 'UnknownOpcode' in error:
            row,pc,value=nums
            code=3
        elif 'NoReturn' in error:
            row,=nums
            code=7
        elif 'BadIndex' in error:
            row,pc,value=nums
            code=5
            name=tables[labels[2]]
        else:
            assert 'error: Empty' in error
            row,=nums
            code=1
    else:
        assert kind in ('Ok','WrongEntry','BadMagic','BadUtf8','GenericStacks'),error
    return tags.index(kind),[table,row,field,x,y,code,pc,name,value,0 if error else len(raw)]

def literal(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def prepare(rows,schema,work):
    binary=bytearray()
    outputs=[]
    tests=[]
    small=[]
    for i,(mode,lent,mask,key,b,error) in enumerate(rows):
        binary.extend(struct.pack('<I',len(b))+mask.to_bytes(16,'little')+bytes([mode,lent,len(key)])+key+b)
        tag,words=expected(schema,b,error)
        outputs.append(f'{tag} {words}')
        if len(b)>1000000:
            # Pilot has a per-test step ceiling. Native runs this full
            # 1.6 MB, 20,000-component graph including the damaged arm.
            assert len(b)==1620256 and words[:3]==[47,15,1]
            continue
        if 91<=i<1917:
            continue
        low,high=mask&((1<<64)-1),mask>>64
        result=' and '.join(f'dst[{j}]=={word}' for j,word in enumerate(words))
        test=f"""
pub fn test_plan_wire_{i}() -> bool:
	facets no_gc, fuel
	var scratch: FixedArray[u32,1024]=fixed_new()
	var dst: FixedArray[u64,10]=fixed_new()
	let tag=plan_codec_probe(data: {literal(b)}, low: {low}, high: {high}, mode: {mode}, entry: {literal(key)}, lent: {str(lent).lower()}, edit scratch: scratch.as_mut_slice(), edit result: dst.as_mut_slice())
	return tag=={tag} and {result}
"""
        tests.append(test)
        if i in (0,2,5,11,53,59,64,73,1945) or (i>=1949 and len(b)>28 and b[28] in (40,48)):
            small.append(test)
    (work/'probes.bin').write_bytes(binary)
    (work/'expected.txt').write_text('\n'.join(outputs)+'\n')
    # One prefix of the same original plan in owned and static mode
    # at every cut. Check that grouping preserves every harvested call.
    cuts=rows[91:1917]
    original=cuts[-1][4]
    packed=bytearray()
    for i,(mode,lent,mask,key,b,error) in enumerate(cuts):
        assert (mode,lent,mask,key,b)==(0,bool(i%2),(1<<60)-1,b'',original[:i//2])
        tag,words=expected(schema,b,error)
        assert tag in (1,10) and words[:3]==[NONE]*3
        packed.extend(struct.pack('<BII',tag,*words[3:5]))
    tests.append(f"""
const PLAN_PROBE_ORIGINAL: Slice[u8]={literal(original)}
const PLAN_PROBE_ERRORS: Slice[u8]={literal(packed)}
fn plan_codec_cut(i: u32) -> bool:
	facets no_gc, fuel
	var scratch: FixedArray[u32,1]=fixed_new()
	var dst: FixedArray[u64,10]=fixed_new()
	let tag=plan_codec_probe(data: PLAN_PROBE_ORIGINAL.take(i/2), low: 1152921504606846975, high: 0, mode: 0, entry: b"", lent: i%2==1, edit scratch: scratch.as_mut_slice(), edit result: dst.as_mut_slice())
	let at=i*9
	if tag!=as_u32(PLAN_PROBE_ERRORS[at]) or dst[0]!=4294967295 or dst[1]!=4294967295 or dst[2]!=4294967295: return false
	return dst[3]==as_u64(PLAN_PROBE_ERRORS.read_u32_le(at+1)) and dst[4]==as_u64(PLAN_PROBE_ERRORS.read_u32_le(at+5))
""")
    for start in range(0,len(cuts),16):
        tests.append(f"""
pub fn test_plan_prefix_{start}() -> bool:
	facets no_gc, fuel
	for i in {start}..<{min(start+16,len(cuts))}:
		if not plan_codec_cut(i): return false
	return true
""")
    body=source(Path(__file__).with_name('probe.lsrk').read_text())
    (work/'wire.lsrk').write_text(body+''.join(tests))
    (work/'short.lsrk').write_text(body+''.join(small))
    return body

if __name__=='__main__':
    import sys
    work=Path.cwd()
    rows=list(read(Path(sys.argv[1])))
    prepare(rows,json.loads((work/'format.json').read_text()),work)

def observations(inputs,select):
    for p in sorted((inputs/'format').glob('*.bin')):
        data=p.read_bytes()
        i=0
        while i<len(data):
            kind=data[i]
            i+=17
            fields=[]
            for _ in range(3):
                n=int.from_bytes(data[i:i+4],'little')
                i+=4
                fields.append(data[i:i+n])
                i+=n
            if kind==select:
                yield fields
        assert i==len(data)

def validations(inputs,schema,extra):
    body=source(Path(__file__).with_name('validation.lsrk').read_text())
    rows=list(observations(inputs,12))
    assert len(rows)==40
    rows.extend(observations(extra,12))
    assert len(rows)==46
    for i,(raw,out,error) in enumerate(rows):
        assert not out
        tag,words=expected(schema,raw,error.decode())
        result=' and '.join(f'words[{j}]=={word}' for j,word in enumerate(words[:9]))
        body+=f"""
pub fn test_plan_validate_{i}() -> bool:
	facets no_gc, fuel
	var words: FixedArray[u64,9]=fixed_new()
	let tag=plan_codec_validation_case(data: {literal(raw)}, lent: {str(i%2==0).lower()}, edit words: words.as_mut_slice())
	return tag=={tag} and {result}
"""
    return body

def structures(inputs,extra):
    body=source(Path(__file__).with_name('structure.lsrk').read_text())
    rows=list(observations(inputs,13))
    assert len(rows)==16
    rows.extend(observations(extra,13))
    assert len(rows)==31
    for count,(raw,expected,error) in enumerate(rows):
        assert not error
        body+=f"""
pub fn test_plan_structure_{count}() -> bool:
	facets no_gc, fuel
	return plan_codec_structure_case(data: {literal(raw)}, expected: {literal(expected)}, lent: {str(count%2==0).lower()})
"""
    return body

def lifetime(rows):
    mode,lent,_,_,raw,error=rows[13]
    assert not lent and mode==1 and not error and len(raw)==925
    return (f'const PLAN_TERMINAL_INPUT: Slice[u8]={literal(raw)}\n'
            +source(Path(__file__).with_name('lifetime.lsrk').read_text()))

def options(extra,schema):
    body=source(Path(__file__).with_name('options.lsrk').read_text())
    rows=list(observations(extra,14))
    assert len(rows)==5
    for i,(base,payload,error) in enumerate(rows):
        tag,words=expected(schema,base,error.decode())
        parts=[]
        for _ in range(3):
            n=int.from_bytes(payload[:4],'little')
            parts.append(literal(payload[4:4+n]))
            payload=payload[4+n:]
        assert not payload
        body+=f"""
pub fn test_plan_options_{i}() -> bool:
	facets no_gc, fuel
	return plan_codec_options_case(data: {literal(base)}, present: {parts[0]}, encoded: {parts[1]}, design: {parts[2]}, tag: {tag}, table: {words[0]}, row: {words[1]}, field: {words[2]})
"""
    return body
