"""Run each tool failure through the real build script, with a disposable rustc."""
import os, re, shutil, subprocess
from pathlib import Path

def failures(d, executable, *args):
    cases={}
    trace=d/'fault.trace'
    for stage,code in [('spawn-markdown',-12),('spawn-reader',-13),
                       ('exit-markdown',-22),('exit-reader',-23)]:
        tool=d/'fault-compiler'
        tool.unlink(missing_ok=True)
        if stage!='spawn-markdown':
            shutil.copy(d/'arguments',tool)
        env=dict(os.environ,OUT_DIR=str(d),RUSTC=str(tool),ARG_LOG=str(d/'fault-log'),
                 FAIL_STAGE=stage,RUST_BACKTRACE='0')
        trace.unlink(missing_ok=True)
        env['ACTIVE_BUILD_TRACE']=str(trace)
        p=subprocess.run([executable,*args],env=env,capture_output=True,text=True)
        assert p.returncode==101,(stage,p)
        if args:
            counts=dict(row.split() for row in trace.read_text().splitlines())
            assert set(counts)=={'web_active_build','web_active_build_payload','web_active_build_error'}
            assert int(counts['web_active_build'])==(8 if stage.endswith('reader') else 6)
            assert int(counts['web_active_build_error'])>=1 and int(counts['web_active_build_payload'])>=3
        else:
            assert not trace.exists()
        panic=p.stderr.split('panicked at ',1)[1].split('\n',1)[1].split('\nnote: run with',1)[0].rstrip()
        cases[code]=panic
    return cases

def vectors(d,record=False):
    messages=failures(d,d/'reference')
    # Debug formatting of ENOENT is supplied by the host OS.
    rows=[]
    for code,text in messages.items():
        if code in (-12,-13):
            assert re.search(r': Os \{ code: 2, .* \}$',text),text
            text=text.split(': Os {')[0]+': @io'
        rows.append(f'{code} {text.encode().hex()}\n')
    path=Path('oracle/build-errors.tsv')
    if record: path.write_text(''.join(rows))
    assert path.read_text()==''.join(rows)
    return messages

def replay(lit):
    result=''
    for row in Path('oracle/build-errors.tsv').read_text().splitlines():
        code,expected=row.split()
        text=bytes.fromhex(expected)
        result+=f'''
pub fn test_web_active_error_{code[1:]}() -> bool:
	facets fuel
	var d: FixedArray[u8,512]=fixed_new()
	let n=web_active_build_error(code: {code}, io: b"@io", edit dst: d.as_mut_slice())
	return n=={len(text)} and d.as_slice().eq_at(0,{lit(expected)})
'''
    return result+mode_one(lit)

def mode_one(lit):
    tests=''
    lines=[b'cargo:rerun-if-changed=@module',b'cargo:rerun-if-changed=@shim',
           b'\0'.join([b'build',b'@module',b'--release',b'--lean',b'--target=wasm32',b'--wasm-shim',b'@shim',b'--wasm-opt-size',b'-o',b'@wasm'])]
    for i,value in enumerate(lines):
        tests+=f'''
pub fn test_web_active_build_k_{i}() -> bool:
	facets fuel
	var d: FixedArray[u8,{len(value)}]=fixed_new()
	if web_active_build_payload(mode: 1, step: {i}, edit dst: d.as_mut_slice().take_mut({len(value)-1}))!=-1: return false
	if web_active_build_payload(mode: 1, step: {i}, edit dst: d.as_mut_slice())!={len(value)}: return false
	return d.as_slice().eq_at(0,{lit(value.hex())})
'''
    return tests+'''
pub fn test_web_active_bad_request() -> bool:
	facets fuel
	var d: FixedArray[u8,16]=fixed_new()
	if web_active_build_payload(mode: 2, step: 0, edit dst: d.as_mut_slice())!=-3: return false
	if web_active_build_payload(mode: 1, step: 3, edit dst: d.as_mut_slice())!=-3: return false
	if web_active_build_payload(mode: 0, step: 4, edit dst: d.as_mut_slice())!=-3: return false
	var s: FixedArray[u32,3]=fixed_new()
	var req: FixedArray[u64,6]=fixed_new()
	var r: FixedArray[u64,7]=fixed_new()
	if web_active_build(mode: 2, event: 0, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=-3: return false
	if web_active_build(mode: 1, event: 3, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=-3: return false
	if web_active_build(mode: 1, event: 0, epoch: 0, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=-3: return false
	if web_active_build(mode: 1, event: 0, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice().take_mut(2), edit request: req.as_mut_slice())!=-3: return false
	if web_active_build(mode: 1, event: 0, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice().take_mut(5))!=-3: return false
	if web_active_build(mode: 1, event: 1, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=-3: return false
	if web_active_build(mode: 1, event: 0, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=2: return false
	r[0]=1
	r[1]=1
	r[3]=1
	if web_active_build(mode: 1, event: 1, epoch: 1, reply: r.as_slice().take(6), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=-3: return false
	for i in 0..<7:
		if i==2: continue
		r[i]+=1
		if web_active_build(mode: 1, event: 1, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())!=-3: return false
		r[i]-=1
	return web_active_build(mode: 1, event: 1, epoch: 1, reply: r.as_slice(), edit state: s.as_mut_slice(), edit request: req.as_mut_slice())==1
'''

def environment(d,exe,*args):
    result={}
    for key in ('OUT_DIR','RUSTC'):
        env=dict(os.environ,OUT_DIR=str(d),RUSTC=str(d/'arguments'),RUST_BACKTRACE='0')
        del env[key]
        p=subprocess.run([exe,*args],capture_output=True,text=True,env=env)
        assert p.returncode==101
        result[key]=[p.stdout,p.stderr.split('panicked at ',1)[1].split('\n')[1]]
    return result
