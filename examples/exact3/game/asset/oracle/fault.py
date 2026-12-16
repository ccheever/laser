"""Run one file's tests in a kmutate copy, without Cargo or the Rust tree."""
import gzip, os, re, subprocess, sys, tempfile, struct
from pathlib import Path

# Group selection is fixed for the whole campaign, including its reference run.
groups = {
    'animation': 'transfer writer owner motion refusals',
    'animation_owner':'owner',
    'animation_write':'writer',
    'arrival':'delivery transfer models shelfframe picturetake owners visits',
    'asset_refusals_wasm':'verdicts model_verdicts motion_counts',
    'example_inputs':'verdicts model_verdicts motion_counts',
    'bundle':'bundle bundles',
    'catalogue':'manual lookup variants wire delivery seeded refusals shelfframe rectpast inside',
    'facts':'schema cursor facts registration decl probe',
    'lib':'limit decl rectangle geometry compose registration',
    'model':'model geometry refusals writer',
    'model_picture':'mipoverflow levels chain mask encoding bad_mips variants',
    'record':'wide unpacked zerowidth faultpic faultsound wire row paint pixel pcm seeded errors delivery refusals fields soundwrite seededwire resized writerects inside visits emptysound',
    'skeleton':'compose',
    'types':'transfer delivery registration',
}
target = Path(sys.argv[1]).stem
wanted = groups[target].split()
# Join in module order, then keep the complete callee closure of these tests.
from join import joined
src = joined + '\n' + '\n'.join(p.read_text() for p in sorted(Path('oracle').glob('replay*.lsrk')))
decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n\t.*)*')
defs={m[1]:m[0] for m in decl.finditer(src)}
calls=[]
pages={}
for line in gzip.decompress(Path('oracle/vectors.gz').read_bytes()).splitlines():
    group, data=line.split()
    group=group.decode()
    if group not in wanted:continue
    row=bytes.fromhex(data.decode())
    if group=='refusals' and row[0] not in {'animation':[5],'record':[1,2],'catalogue':[3],'model':[4]}[target]:continue
    if group=='wire' and ((row[0]==3)!=(target=='catalogue')):continue
    if group=='motion' and len(row)>4096:continue
    pages.setdefault(group,[]).append(row)
assert set(pages)==set(wanted)
if target=='asset_refusals_wasm':
    # The example's private offset helper must check the last four-byte
    # count independently of whether the outer record itself is valid.
    # Extend the name pool of the committed single-node example until
    # that count is exactly at the end, then one byte past it.
    motion=pages['model_verdicts'][0][392:940]
    assert len(motion)==548 and motion[-4:]==b'root'
    for size,expected in [(7632,7628),(7631,0)]:
        wire=bytearray(motion)+bytes(size-len(motion))
        struct.pack_into('<I',wire,32,size-544)
        literal=''.join(f'\\x{x:02x}' for x in wire)
        name=f'fault_offset_{size}'
        defs[name]=f'fn {name}() -> bool:\n\treturn ga_motion_offset(b"{literal}")=={expected}'
        calls.append(name+'()')
for g,rows in pages.items():
    if target=='example_inputs':
        calls.append(f'ga_example_{g}()=={int.from_bytes(rows[0][:4 if g=="motion_counts" else 8],"little")}')
        continue
    for i in range(0,len(rows),32):
        page=rows[i:i+32]
        blob=b''.join(struct.pack('<I',len(r))+r for r in page)
        literal=''.join(f'\\x{x:02x}' for x in blob)
        name=f'fault_{g}_{i}'
        defs[name]=f'''fn {name}() -> bool:
	let data=b"{literal}"
	var at: u32=0
	for i in 0..<{len(page)}:
		let n=data.read_u32_le(at)
		let tail=data.tail(at+4)
		if not ga_replay_{g}(tail.take(n)): return false
		at+=4+n
	return at==data.len'''
        calls.append(name+'()')
defs['check_cases']='pub fn check_cases() -> u32:\n'+''.join(f'\tif not ({call}): return {i+1}\n' for i,call in enumerate(calls))+'\treturn 0'
todo=['check_cases']
used=set()
while todo:
    fn=todo.pop()
    if fn in used:continue
    used.add(fn)
    todo.extend(n for n in re.findall(r'\b(\w+)\(',defs[fn]) if n in defs)
unit=decl.sub('',src)+'\n'+'\n'.join(body for key,body in defs.items() if key in used)+'\n'
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    p=Path(tmp)/'fault.lsrk'
    p.write_text(unit)
    res=subprocess.run([os.environ['LASER'],'run',str(p),'--entry','check_cases'],stdout=subprocess.PIPE,text=True)
    if res.returncode or res.stdout.strip()!='0':
        answer=res.stdout.strip()
        if answer.isdigit() and 0<int(answer)<=len(calls): print('failed',calls[int(answer)-1])
        else: print(answer[:200])
        sys.exit(1)
