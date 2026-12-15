import hashlib,json,os,platform,re,shutil,subprocess,sys
from pathlib import Path

s=Path(os.environ['S'])
lane=s.parent
laser=os.environ['LASER']
stock=s/'stock'
pin=Path(os.environ['KPORT'])/'compiler-pin'
start=pin.read_text().strip()
commands=[]
def run(*args,cwd=None,log=None,mutant=False):
    commands.append(' '.join(map(str,args)).replace(str(s),'$S').replace(laser,'$LASER'))
    print(commands[-1],flush=True)
    proc=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    result=proc.stdout+proc.stderr
    if log: (s/log).write_text(result)
    if mutant:
        if proc.returncode and 'FAIL' in result and 'test_col_' in result: return
    elif not proc.returncode: return proc.stdout
    sys.exit(result[-3000:])

def workspace(root):
    root.mkdir(exist_ok=True)
    shutil.copytree(lane/'rust/store',root/'store',dirs_exist_ok=True)
    shutil.copyfile('oracle/Cargo.lock',root/'Cargo.lock')
    (root/'Cargo.toml').write_text('''[workspace]
members=["store/*"]
resolver="2"
[workspace.package]
edition="2021"
version="0.1.0"
license="MIT"
''')
    ex=root/'store/collection/examples'
    ex.mkdir(exist_ok=True)
    return ex
def literal(b):
    return 'b"'+''.join('\\x%02x'%v for v in b)+'"'

ex=workspace(stock)
src=Path('storage.lsrk').read_text()
module=s/'col.lsrk'
module.write_text(src)
run(laser,'build',module,'--release','--lean','--target=native64','--emit-abi',s/'native','--static-lib',s/'native/libcol.a',log='native.log')
if sys.argv[1:]==['bench']:
    shutil.copyfile('oracle/bench.rs',ex/'bench.rs')
    run('cargo','rustc','--offline','--locked','--release','-p','exact-collection','--example','bench','--','-L',s/'native','-l','static=col',cwd=stock,log='bench-build.log')
    run('/usr/bin/time','-l',Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/bench',log='bench.log')
    print((s/'bench.log').read_text())
    sys.exit()
lean={}
for target in ['native64','wasm32']:
    j=json.loads(run(laser,'verify',module,'--lean','--target='+target,'--json',log=target+'.json'))
    assert j['ok'] and j['lean_certify_ok'] and j['verification_mode']=='lean4'
    a=j['lean_approved_sites']
    lean[target]=dict(approved=a,residual=j['lean_total_sites']-a,functions=j['total_fns'])
r1=commands[:]
commands.clear()
shutil.copyfile('oracle/harvest.rs',ex/'harvest.rs')
vectors=run('cargo','run','--offline','--locked','--quiet','-p','exact-collection','--example','harvest',cwd=stock,log='harvest.log')
Path('oracle/vectors.txt').write_text(vectors)
data=b''.join(int(i).to_bytes(4,'big')+bytes.fromhex(v) for i,v in map(str.split,vectors.splitlines()))
test='''
@export_abi
pub fn test_col_prefix() -> bool:
	let data=DATA
	var dst: FixedArray[u8,6]=fixed_new()
	for i in 0..<COUNT:
		let at=i*10
		var id: u32=0
		for j in 0..<4:
			id=(id<<8)|as_u32(data[at+j])
		if col_collection_prefix(id:, edit dst: dst.as_mut_slice())!=6: return false
		for j in 0..<6:
			if dst[j]!=data[at+4+j]: return false
	return true
'''.replace('DATA',literal(data)).replace('COUNT',str(len(data)//10))
replay=s/'replay.lsrk'
replay.write_text(src+test)
run(laser,'test',replay,'--target=native64',log='test.log')
print((s/'test.log').read_text()[-400:])
run(laser,'build',replay,'--target=wasm32','--release','--lean','-o',s/'replay.wasm',log='wasm.log')
wasm=int(run('node','oracle/wasm.js'))
seeds=[('tag: 67','tag: 66')]
for i,(before,after) in enumerate(seeds):
    assert src.count(before)==1
    mutant=s/'mutant.lsrk'
    mutant.write_text(src.replace(before,after)+test)
    run(laser,'test',mutant,'--target=native64',log=f'mutant{i}.log',mutant=True)
assert pin.read_text().strip()==start
evidence=dict(compiler_pin=start,rust_pin=(Path(os.environ['KPORT'])/'exact3-pin').read_text().strip(),
    host=platform.platform(),rungs={1:dict(commands=r1,lean=lean),
    2:dict(commands=commands,three_arm_tests=int(re.search(r'(\d+)/\d+ passed',(s/'test.log').read_text())[1]),
        wasm_tests=wasm,vectors=len(vectors.splitlines()),sha256=hashlib.sha256(vectors.encode()).hexdigest(),mutations=len(seeds)),
    3:dict(commands=[],passed=0)})
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
