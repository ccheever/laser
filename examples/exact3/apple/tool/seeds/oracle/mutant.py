from wide_tests import wide_tests
import lzma, hashlib, os, subprocess, tempfile
from pathlib import Path
from replay import replay
from state import state
from bootstrap import w

def hooks():
    import json
    tests=''
    for i,line in enumerate(Path('oracle/hooks.txt').read_text().splitlines()):
        name=['session_stubs','image_stub'][i%2]
        n=len(json.loads(line))
        flag=str(i>=2).lower()
        tests+=f'''
pub fn test_hooks_{i}() -> bool:
	var buf: FixedArray[u8,512]=fixed_new()
	buf[0]=13
	let n=at_emit_release_{name}(emit: {flag}, edit dst: buf.as_mut_slice().take_mut({max(0,n-1)}))
	if n != -{n} or buf[0]!=13: return false
	let m=at_emit_release_{name}(emit: {flag}, edit dst: buf.as_mut_slice().take_mut({n}))
	return m=={n} and buf.as_slice().eq_at(0,b{line})
'''
    return tests

def program(path,small):
    vectors=path/'replay-inputs.jsonl'
    vectors.write_bytes(lzma.decompress(Path('oracle/vectors.jsonl.xz').read_bytes()))
    assert hashlib.sha256(vectors.read_bytes()).hexdigest()==Path('oracle/vectors.sha256').read_text().strip()
    return replay(path,vectors,small)+hooks()+state(vectors)+Path('oracle/audit.lsrk').read_text()+wide_tests()

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=w) as tmp:
        path=Path(tmp)
        tests=program(path,True)
        count=tests.count('\npub fn test_')
        (path/'fault.lsrk').write_text(tests.replace('\npub fn test_','\n@export_abi\npub fn test_'))
        subprocess.run([os.environ['LASER'],'build','fault.lsrk','--release','--lean','--target=wasm32',
                        '--wasm-ld-arg=-zstack-size=2097152','-o','fault.wasm'],cwd=path,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve(),'fault.wasm',str(count)],cwd=path,check=True)
