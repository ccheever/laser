"""Replay the original symlink resolution requests on Unix byte paths."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"chain_vectors.jsonl"


def inputs():
    for p in (b"",b".",b"/",b"//",b"..",b"/../..",b"/f",b"/a/.//f/../b",b"config",b"a/f",
              b"../.cargo/config",b"/a/./.cargo///config",b"/a/..//b/config",b"/a/../..//b",
              b"/a/././b/././../.",b"/..x/.././..a/f",b"//\xff/f",b"/a/..",b"./.../a/.."):
        yield p,b"unused",b"unused"
    for p in (b"/link",b"/link/config",b"/a/b/link/./../f",b"a/link//z/./config",b"/link/."):
        for link in (b".",b"..",b"/",b"../z",b"/abs/x/",b"dir/f",b"/other",b"other",b"../\xff"):
            yield p,link,b"../final"
    yield b"/link",b"/link",b"unused"


def harvest(work):
    s=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    i=s.index("    fn watch_config_chain(")
    code=s[i:s.index("\n    }",i)+6]
    assert code.count("std::env::current_dir()")==1
    (work/"chain_original.rs").write_text("impl ReadFiles {\n"+code.replace("std::env::current_dir()","cwd()")+"\n}\n")
    shutil.copyfile(Path(__file__).with_name("chain_reference.rs"),work/"chain_reference.rs")
    subprocess.run(["rustc","--edition=2021","chain_reference.rs","-o","chain_reference"],cwd=work,check=True)
    rows=[]
    for args in inputs():
        trace=subprocess.check_output([work/"chain_reference",*args],cwd=work,text=True).splitlines()
        rows.append(json.dumps([args[0].hex(),trace]))
    return "".join(row+"\n" for row in rows)


def emit(code,call,value):
    n=len(value)
    code.append(f"\tif {call})!={n} or not buf.as_slice().eq_at(0,{literal(value)}): return false")


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        raw,events=json.loads(line)
        path=bytes.fromhex(raw)
        code=[f"pub fn test_at_chain_{i}() -> bool:","\tfacets fuel",
              "\tvar state: FixedArray[u32,2]=fixed_new()","\tvar buf: FixedArray[u8,128]=fixed_new()",
              "\tstate[0]=8","\tstate[1]=9"]
        def step(phase,kind):
            return f"at_chain_step(phase: {phase}, kind: {kind}, path: {literal(path)}, edit state: state.as_mut_slice())"
        def require(phase,kind,request):
            code.append(f"\tif {step(phase,kind)}!={request}: return false")
        phase=0
        cursor=0
        if events[0].startswith("cwd:"):
            require(0,0,1)
            cwd=bytes.fromhex(events.pop(0)[4:])
            current=cwd+b"/"+path
            emit(code,f"at_chain_path(phase: 1, path: {literal(path)}, cwd: {literal(cwd)}, edit dst: buf.as_mut_slice()",current)
            path=current
            phase=1
        if events[-1].startswith("error:"):
            assert events[:-1]==["meta:"+raw,"link:"+raw,"target:"+raw]*40+["meta:"+raw]
            require(0,0,2)
            code.extend(["\tfor j in 0..<40:",f"\t\tif {step(2,3)}!=5: return false",
                         f"\t\tif {step(5,0)}!=6: return false",f"\t\tif {step(6,0)}!=2: return false"])
            require(2,3,8)
            msg=events[-1].split(":",1)[1].encode()
            emit(code,f"at_chain_limit(display: {literal(path)}, edit dst: buf.as_mut_slice()",msg)
            yield "\n".join(code)+"\n\treturn true\n"
            continue
        while events[0]!="ok:":
            meta=events.pop(0)
            name,value=events.pop(0).split(":")
            assert meta=="meta:"+value
            prefix=bytes.fromhex(value)
            kind={"file":1,"dir":2,"link":3}[name]
            match=next(m for m in re.finditer(b"[^/]+",path[cursor:]) if m.group() not in (b".",b".."))
            cursor+=match.end()
            require(phase,0,2)
            code.append(f"\tif state[0]!={cursor}: return false")
            emit(code,f'at_chain_path(phase: 2, path: {literal(path[:cursor])}, cwd: b"", edit dst: buf.as_mut_slice()',prefix)
            require(2,kind,kind+2)
            phase=kind+2
            if name=="link":
                require(5,0,6)
                target=bytes.fromhex(events.pop(0).split(":")[1])
                suffix=path[cursor:]
                base=prefix.rsplit(b"/",1)[0]+b"/"
                path=(target if target.startswith(b"/") else base+target)+suffix
                emit(code,f"at_chain_target(prefix: {literal(prefix)}, target: {literal(target)}, suffix: {literal(suffix)}, edit dst: buf.as_mut_slice()",path)
                cursor=0
                phase=6
        require(phase,0,7)
        yield "\n".join(code)+"\n\treturn true\n"
    yield '''pub fn test_at_chain_protocol() -> bool:
	facets fuel
	var state: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u8,8]=fixed_new()
	if at_chain_step(phase: 0, kind: 0, path: b"/a", edit state: state.as_mut_slice().take_mut(1))!=0: return false
	for i in 0..<12:
		if i>6 and at_chain_step(phase: i, kind: 0, path: b"/b", edit state: state.as_mut_slice())!=0: return false
		if i!=1 and i!=2 and at_chain_path(phase: i, path: b"/a", cwd: b"", edit dst: dst.as_mut_slice())!= -1: return false
		if i==0 or i>3:
			if at_chain_step(phase: 2, kind: i, path: b"/d", edit state: state.as_mut_slice())!=0: return false
	if at_chain_step(phase: 0, kind: 0, path: b"/.", edit state: state.as_mut_slice())!=7: return false
	if at_chain_step(phase: 1, kind: 0, path: b"./d", edit state: state.as_mut_slice())!=2 or state[0]!=3: return false
	return at_chain_path(phase: 2, path: b"/aa", cwd: b"", edit dst: dst.as_mut_slice().take_mut(2))== -3
'''
