from pathlib import Path
print(Path("oracle/private.lsrk").read_text())
lines=Path("oracle/grid.tsv").read_text().splitlines()
for j in range(0,len(lines),12):
    print(f"pub fn test_cc_grid{j}() -> bool:")
    for line in lines[j:j+12]:
        a,b,c=line.split()
        print(f"\tif cc_grid(core: f64_from_bits({a}), reference: f64_from_bits({b}))!={c}: return false")
    print("\treturn true")
def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s)+'"'
print("""fn cc_try_source(mode: u32, src, want: Slice[u8], ok: bool) -> bool:
	facets fuel
	var a: FixedArray[u8, 2048]=fixed_new()
	var b: FixedArray[u8, 2048]=fixed_new()
	let steps=cc_steps(mode)
	var n=cc_source(mode:, step: 0, s: src, edit dst: a.as_mut_slice())
	if n==EC_SHORT: return not ok
	if steps>1:
		n=cc_source(mode:, step: 1, s: a.as_slice().take(n), edit dst: b.as_mut_slice())
		if n==EC_SHORT: return not ok
		if steps==2: return ok and n==want.len and b.as_slice().eq_at(0, want)
		n=cc_source(mode:, step: 2, s: b.as_slice().take(n), edit dst: a.as_mut_slice())
		if n==EC_SHORT: return not ok
	return ok and n==want.len and a.as_slice().eq_at(0, want)
""")
for i,line in enumerate(Path('oracle/source.tsv').read_text().splitlines()):
    m,s,r=line.split('\t')
    print(f'pub fn test_cc_source{i}() -> bool:')
    print(f'\treturn cc_try_source(mode: {m}, src: {lit(bytes.fromhex(s))}, want: {lit(bytes.fromhex(r.replace("-","")))}, ok: {str(r!="-").lower()})')
import json,re,struct
for i,line in enumerate(Path('oracle/trace.txt').read_text().splitlines()):
    name,seq=line.split()
    print(f'''pub fn test_cc_notes{i}() -> bool:
	facets fuel
	var d: FixedArray[u8, 8]=fixed_new()
	let n=cc_schedule(name: b"{name}", edit dst: d.as_mut_slice())
	return n=={len(seq)} and d.as_slice().eq_at(0, b"{seq}")''')
print('''fn cc_replay_rows(n, i: u32, spec: u64, name: Slice[u8], size, hash: u32) -> bool:
	facets fuel
	let t=cc_row(n:, i:)
	if (t&0xffffffff00ffffff)!=spec: return false
	var d: FixedArray[u8, 352]=fixed_new()
	let op=as_u32((t>>8)&255)
	let at=as_u32(t>>32)
	let k=cc_name(subject: as_u32(t&255), op:, at:, n:, edit dst: d.as_mut_slice())
	if k!=name.len or not d.as_slice().eq_at(0, name): return false
	if n>10: return true
	let m=cc_body(n:, op:, at:, edit dst: d.as_mut_slice())
	if m!=size: return false
	var h: u32=0
	for j in 0..<m: h=h*%31+%as_u32(d[j])
	return h==hash
''')
for line in Path('oracle/vectors.txt').read_text().splitlines():
    if not line.startswith("row "): continue
    _,n,i,s,op,at,law,name,size,h=line.split()
    spec=int(s)+(int(op)<<8)+(int(law)<<16)+(int(at)<<32)
    if i=='0': print(f'pub fn test_cc_rows{n}() -> bool:\n\tfacets fuel')
    print(f'\tif not cc_replay_rows(n: {n}, i: {i}, spec: {spec}, name: b"{name}", size: {size}, hash: {h}): return false')
    if i=='23':print('\treturn true')
print('''fn cc_replay_judge(law: u32, allowance: f64, shown: bool, words, expected, messages: Slice[u8]) -> bool:
	facets fuel
	var r: FixedArray[u64, 128]=fixed_new()
	let count=words.len/8
	for i in 0..<count:
		r[i]=as_u64(words.read_u32_le(i*8))|(as_u64(words.read_u32_le(i*8+4))<<32)
	var dst: FixedArray[u64, 128]=fixed_new()
	let n=cc_judge(law:, allowance:, notes: false, whole: false, shown:, trace: false, r: r.as_slice().take(count), edit dst: dst.as_mut_slice())
	if n!=expected.len/3*5: return false
	let failures=n/5
	var pos: u32=0
	var text: FixedArray[u8, 512]=fixed_new()
	for i in 0..<failures:
		for j in 0..<3:
			if dst[i*5+j]!=as_u64(expected[3*i+j]): return false
		let k=cc_verdict(name: b"operation", law:, row: dst.as_slice().tail(i*5).take(5), edit dst: text.as_mut_slice())
		if k>messages.len-pos or not messages.eq_at(pos,text.as_slice().take(k)): return false
		pos+=k
	return pos==messages.len
''')
for i,line in enumerate(Path('oracle/judge.jsonl').read_text().splitlines()):
    law,a,shown,words,errors=json.loads(line)
    tags=[]
    for msg in errors:
        if 'attempts at' in msg: tag=4
        elif 'blocked takes beside' in msg:tag=3
        elif 'acknowledge' in msg:tag=2
        elif 'input' in msg:tag=1
        elif 'blocked take' in msg:tag=6
        else:tag=5 if law!=2 or 'take 1' in msg else 7
        idx=int(re.search(r'take (\d+)',msg)[1]) if tag>=5 else 0
        if tag==5 and idx==3 and words[13]==0:tag=7
        size=int(re.findall(r'(?:to|at) (\d+)',msg)[-1])
        tags.extend([tag,[10,100,1000,10000].index(size),idx])
    data=struct.pack(f'<{len(words)}Q',*words)
    print(f'pub fn test_cc_judge{i}() -> bool:\n\tfacets fuel\n\treturn cc_replay_judge(law: {law}, allowance: {a}, shown: {str(shown).lower()}, words: {lit(data)}, expected: {lit(tags)}, messages: {lit("".join(errors).encode())})')
scripts=[['OBPO','oglsrKOAPO','oglsf!pagstKOLPO','oglsf!pagstKOLPO','oglsf!pagstKOLPO','oglsf!pagstKOLPO','oglsf!pagstKOLPO','oglsf!pagstKOLPO','oglswjKOChPO','oglsuKOAPO'],['oglswmsjKXhP'],['ogls1OAPO','ogls1!dasvOTPO','ogls1!dasvOGPO'],['ogls1!dasz!yagbscOLPO'],['ogs0ls21!das3vxs4bs5'],['f!pagPtqP','r!P'],['xP'],['UPR','TPR','WRpagstLPD'],['BP1HQ','1!dasz!yagbstLP1HQ','1!dasz!yagbsnLP1HQ','1EPFPzHQbs','vTPzHQ','1!dasGP1HQ','vxszSPMPNPzHQ']]
for family,seqs in enumerate(scripts):
    print(f'pub fn test_cc_requests{family}() -> bool:\n\tfacets fuel\n\tvar d: FixedArray[u8, 64]=fixed_new()')
    for op,seq in enumerate(seqs):
        print(f'\tif cc_drive(family: {family}, op: {op}, setup: false, odd: false, last: false, edit dst: d.as_mut_slice())!={len(seq)} or not d.as_slice().eq_at(0, b"{seq}"): return false')
    print('\treturn true')
for f,seqs in [(5,['oglP']),(6,['oglP1!daPv']),(7,['oglsr','ogls1!dasv','oglsf']),(8,['','ogls','ogls','ogls','ogls1!das','ogls','ogls1!das'])]:
    print(f'pub fn test_cc_setup{f}() -> bool:\n\tfacets fuel\n\tvar d: FixedArray[u8, 24]=fixed_new()')
    for op,seq in enumerate(seqs):
        print(f'\tif cc_drive(family: {f}, op: {op}, setup: true, odd: false, last: false, edit dst: d.as_mut_slice())!={len(seq)} or not d.as_slice().eq_at(0, b"{seq}"): return false')
    print('\treturn true')
print("""fn cc_phase_replay(mask: u64, want: Slice[u8]) -> bool:
	facets fuel
	var d: FixedArray[u64, 7]=fixed_new()
	var buf: FixedArray[u8, 160]=fixed_new()
	for i in 0..<6: d[i]=as_u64(i)*12345
	d[6]=mask
	if cc_kinds(d: d.as_slice(), edit dst: buf.as_mut_slice().take_mut(want.len-1))!=EC_SHORT: return false
	let n=cc_kinds(d: d.as_slice(), edit dst: buf.as_mut_slice().take_mut(want.len))
	return n==want.len and buf.as_slice().eq_at(0, want)
""")
for line in Path('oracle/vectors.txt').read_text().splitlines():
    if not line.startswith("phase "):continue
    _,mask,want=line.split()
    if int(mask)%8==0:print(f'pub fn test_cc_phase_mask{mask}() -> bool:\n\tfacets fuel')
    print(f'\tif not cc_phase_replay(mask: {mask}, want: {lit(want.encode())}): return false')
    if int(mask)%8==7: print('\treturn true')
print("""fn cc_build_probe(cursor, spec: u32, name: Slice[u8]) -> bool:
	facets fuel
	var d: FixedArray[u8, 64]=fixed_new()
	if cc_build(cursor:, success: false, edit dst: d.as_mut_slice())!=EC_SHORT: return false
	if name.len>0 and cc_build(cursor:, success: true, edit dst: d.as_mut_slice().take_mut(name.len-1))!=EC_SHORT: return false
	let got=cc_build(cursor:, success: true, edit dst: d.as_mut_slice().take_mut(name.len))
	return got==spec and d.as_slice().eq_at(0, name)

pub fn test_cc_build_order() -> bool:
	facets fuel""")
slot=0
for i,line in enumerate(Path('oracle/build.trace').read_text().splitlines()+['done']):
    parts=line.split()
    path=''
    if line=='output': spec=1
    elif line.startswith('cargo:'):spec,path=2,line.split('=')[1]
    elif parts[0]=='read':spec,path=3+(slot<<8),parts[1]
    elif parts[0]=='compile':
        assert int(parts[1])==slot
        spec=4+(slot<<8)+([0,1,0,2,3,4,5][slot]<<16)
        slot+=1
    elif parts[0]=='path':spec,path=5+(int(parts[1])<<8),parts[2]
    elif parts[0]=='write':spec,path=int(parts[2])+(int(parts[1])<<8),parts[3]
    elif parts[0]=='emit':spec=7+(int(parts[1])<<8)
    else:assert line=='done'; spec=0
    print(f'\tif not cc_build_probe(cursor: {i}, spec: {spec+(len(path)<<24)}, name: b"{path}"): return false')
print('\treturn cc_build_probe(cursor: 45, spec: 4294967295, name: b"")')
print("""fn cc_launch_probe(arg: Slice[u8], ins: u64, want: Slice[u8]) -> bool:
	facets fuel
	var d: FixedArray[u8, 96]=fixed_new()
	if cc_launch_request(step: 0, arg:, success: true)!=1: return false
	let measure=cc_launch_request(step: 1, arg:, success: true)
	if want.len==0: return measure==0
	if measure!=2 or cc_launch_request(step: 2, arg:, success: true)!=3: return false
	if cc_report(instructions: ins, ns: 1122334455, edit dst: d.as_mut_slice().take_mut(want.len-1))!=EC_SHORT: return false
	let n=cc_report(instructions: ins, ns: 1122334455, edit dst: d.as_mut_slice().take_mut(want.len))
	if n!=want.len or not d.as_slice().eq_at(0, want): return false
	if cc_launch_request(step: 3, arg:, success: true)!=4: return false
	return cc_launch_request(step: 4, arg:, success: true)==0

pub fn test_cc_launch_trace() -> bool:
	facets fuel
	if cc_launch_request(step: 5, arg: b"", success: true)!=EC_SHORT: return false
	for i in 0..<5:
		if cc_launch_request(step: i, arg: b"", success: false)!=EC_SHORT: return false""")
for line in Path('oracle/launch.trace').read_text().splitlines():
    arg,ins,record=line.split('\t')
    record=record.removeprefix("RECORD")
    assert not record or record.startswith('open{')
    print(f'\tif not cc_launch_probe(arg: {lit(arg.encode())}, ins: {ins}, want: {lit(record[4:].encode())}): return false')
print('\treturn true')
print("""fn cc_product_trace(i, fault: u32, ok: bool, steps: Slice[u8]) -> bool:
	facets fuel
	var step=cc_complete(which: i, step: 0, result: 1)
	var takes: u32=0
	for j in 0..<steps.len:
		if step!=as_u32(steps[j])-48: return false
		if step==7: takes+=1
		var result: u32=1
		if step==fault or (step==7 and takes>2): result=0
		step=cc_complete(which: i, step:, result:)
	if ok: return step==9
	return step==10""")
for line in Path('oracle/products.trace').read_text().splitlines():
    i,fault,ok,steps,stem,layout,*bits=line.split()
    if fault=='0':
        print(f'pub fn test_cc_product{i}() -> bool:\n\tfacets fuel\n\tvar d: FixedArray[u8, 8]=fixed_new()')
        print(f'\tif cc_binding(i: {i}, edit dst: d.as_mut_slice().take_mut({len(stem)-1}))!=EC_SHORT: return false')
        print(f'\tif cc_binding(i: {i}, edit dst: d.as_mut_slice().take_mut({len(stem)}))!={int(layout)*256+len(stem)} or not d.as_slice().eq_at(0,b"{stem}"): return false')
        for k,b in enumerate(bits):
            call=f'cc_screen({k})' if k<3 else f'cc_metric(size: f32_from_bits(0x407fffff), bytes: 5, field: {k-3})'
            print(f'\tif f32_to_bits({call})!={b}: return false')
    print(f'\tif not cc_product_trace(i: {i}, fault: {fault}, ok: {str(ok=="1").lower()}, steps: b"{steps}"): return false')
    if fault=='8':print('\treturn true')
print("pub fn test_cc_groups() -> bool:\n\tfacets fuel\n\tvar d: FixedArray[u8, 64]=fixed_new()")
for line in Path('oracle/turns.trace').read_text().splitlines():
    i,name,law=line.split()
    spec=(int(i)<<32)+(1<<24)+(int(law)<<16)
    print(f'\tif cc_group(notes: true, i: {int(i)-1})!={spec}: return false')
    print(f'\tif cc_subject_name(notes: true, i: {int(i)-1}, edit dst: d.as_mut_slice())!={len(name)} or not d.as_slice().eq_at(0,b"{name}"): return false')
for line in Path('oracle/vectors.txt').read_text().splitlines():
    if not line.startswith("row 10 "):continue
    _,n,i,subject,op,at,law,name,*_=line.split()
    print(f'\tif cc_group(notes: false, i: {i})!=cc_row(n: 10, i: {i}): return false')
    print(f'\tif cc_subject_name(notes: false, i: {i}, edit dst: d.as_mut_slice())!={len(name)} or not d.as_slice().eq_at(0,b"{name}"): return false')
print('\treturn true')
print(Path('oracle/transfer.lsrk').read_text())

# These observations are harvested from the Rust API, including the
# binary32 inputs before promotion and the unmodified counter groups.
facts=[line.split('\t') for line in Path('oracle/facts.tsv').read_text().splitlines()]
coords=[f[1:] for f in facts if f[0]=='class']
for first in range(0,len(coords),11):
    print(f'''pub fn test_cc_coordinates_{first}() -> bool:
	facets fuel
	var core: FixedArray[f32, 1]=fixed_new()
	var reference: FixedArray[f32, 1]=fixed_new()''')
    for x,y,k in coords[first:first+11]:
        print(f'''	core[0]=f32_from_bits({x})
	reference[0]=f32_from_bits({y})
	if cc_compare(a: reference.as_slice(),b: core.as_slice())!={k}: return false''')
    print('\treturn true')
for i,(kind,*values) in enumerate(facts):
    if kind=='capture':
        print(f'''pub fn test_cc_empty_capture() -> bool:
	var state: FixedArray[CCCapture, 1]=fixed_new()
	if cc_capture_event(event: 0,checked: true,charge: 0,edit state: state.as_mut_slice())!=0: return false
	return cc_capture_event(event: 2,checked: true,charge: 0,edit state: state.as_mut_slice())=={values[0]}''')
    if kind!='counts':continue
    group,text,*fields=values
    size=len(fields)//2
    print(f'''pub fn test_cc_counted_{i}() -> bool:
	facets fuel
	var t: FixedArray[u64, {size*3}]=fixed_new()
	var r: FixedArray[CCCount, {size}]=fixed_new()
	var d: FixedArray[u8, 512]=fixed_new()
	if cc_counts(group: {group},text: {lit(text.encode())},edit triples: t.as_mut_slice(),edit rows: r.as_mut_slice(),edit names: d.as_mut_slice())!={size}: return false''')
    start=0
    for j,(key,value) in enumerate(zip(fields[::2],fields[1::2])):
        end=start+len(key.encode())
        print(f'''	if r[{j}].start!={start} or r[{j}].end!={end} or r[{j}].value!={value}: return false
	if not d.as_slice().eq_at({start},{lit(key.encode())}): return false''')
        start=end
    print('\treturn true')
