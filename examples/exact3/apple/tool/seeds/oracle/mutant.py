import hashlib, os, subprocess, tempfile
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
    vectors=w/'vectors.jsonl'
    assert hashlib.sha256(vectors.read_bytes()).hexdigest()==Path('oracle/vectors.sha256').read_text().strip()
    return replay(path,vectors,small)+hooks()+state(vectors)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=w) as tmp:
        path=Path(tmp)
        (path/'fault.lsrk').write_text(program(path,True))
        subprocess.run([os.environ['LASER'],'test','fault.lsrk','--pilot-fuel','200000000','--json'],cwd=path,check=True)
