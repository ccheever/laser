"""Replay pinned compile_archive with recorded host completions."""
import json
import os
from pathlib import Path
import shutil
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"compile_vectors.jsonl"


def inputs():
    release="toolchain/device/release.toml"
    base=["rustc","-p","my-tool","--target","host","--target-dir","dest"]
    for script in ["n","e","b","fr","fb","ff","fn","fe"]:
        yield script,"/workspace",base
        yield script,"",base+["--config",release,"--","other"]
    for directory in ["","x","..",".","/","///","/x","a//b/.","a/../x","/x/./y//","./dir","π/d"]:
        yield "b","",base[:-1]+[directory,"--config="+release]
    for extra in [[],["--"],["--config"],["--config","--",release],["--","--config",release],
                  ["--config="+release+" "],["--config=",release],["--config",release+"x"],
                  ["--config","--config",release],["--config",release,"--","--"],
                  ["",release,"--config="+release,"x"],["--config="+release,"--config",release]]:
        yield "b","/s",base+extra
    yield "w","/tmp",base+["--config",release]
    for args in [[],["--target"],base[:3],base[:5],base[:-1],["--",*base],["--target-dir","--",*base]]:
        yield "b","/w",args


def harvest(work):
    orig=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    source=(orig/"catalogue.rs").read_text()
    text=(orig/"catalogue_recipe.rs").read_text().splitlines()[0]+"\n"
    for sig in ["fn cargo_options_end(","fn flag<'a>(","fn recipe_configs(","fn package(","fn recipe_target(",
                "fn archive_path(","fn archive_directory(","pub(super) fn compile_archive("]:
        start=source.index(sig)
        text+=source[start:source.index("\n}",start)+2]+"\n"
    (work/"compile_original.rs").write_text(text)
    shutil.copyfile(Path(__file__).with_name("compile_reference.rs"),work/"compile_reference.rs")
    subprocess.run(["rustc","--edition=2021","compile_reference.rs","-o","compile_reference"],cwd=work,check=True)
    rows=[]
    for script,root,args in inputs():
        events=subprocess.check_output([work/"compile_reference",script,root,*args],cwd=work,text=True).splitlines()
        rows.append(json.dumps([script,root,args,events]))
    return "".join(row+"\n" for row in rows)


def pack(args,stem,code):
    raw=b""
    code.append(f"\tvar {stem}: FixedArray[u32,{len(args)+1}]=fixed_new()")
    for i,arg in enumerate(args,1):
        raw+=arg.encode()
        code.append(f"\t{stem}[{i}]={len(raw)}")
    return literal(raw)


def frame(code,call,want):
    n=len(want)
    code.extend([f"\tfor j in 0..<{n}:", "\t\tbuf[j]=177",
                 f"\t\tif {call}.take_mut(j))!=-{n} or buf[j]!=177: return false",
                 f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(want)}): return false"])


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        script,root,args,events=json.loads(line)
        data=[(r[0],bytes.fromhex(r[1:])) for r in events]
        final=[v.decode() for k,v in data if k=="S"]
        get=lambda key:next((v for k,v in data if k==key),None)
        code=[f"pub fn test_at_compile_{i}() -> bool:","\tfacets fuel",
              "\tvar buf: FixedArray[u8,192]=fixed_new()"]
        raw=pack(args,"cuts",code)
        if final==args:
            frame(code,f"at_catalogue_archive_path(workspace: {literal(root.encode())}, args: {raw}, cuts: cuts.as_slice(), directory_only: false, edit dst: buf.as_mut_slice()",b"\x04"+get("-"))
        else:
            at=final.index("--message-format=json")
            assert args==final[:at]+final[at+1:]
            code.append("\tvar index: FixedArray[u32,1]=fixed_new()")
            for config,option in [("true",b"--config"),("false",final[at].encode())]:
                frame(code,f"at_catalogue_option(args: {raw}, cuts: cuts.as_slice(), config: {config}, edit index: index.as_mut_slice(), edit dst: buf.as_mut_slice()",option)
                code.append(f"\tif index[0]!={at}: return false")
            body=pack(final,"after",code)
            target=get("T")
            frame(code,f"at_catalogue_archive_path(workspace: {literal(root.encode())}, args: {body}, cuts: after.as_slice(), directory_only: true, edit dst: buf.as_mut_slice()",b"\0"+target)
            wrapper=get("W")
            tag=b"\0" if wrapper is None else b"\x01"+wrapper
            if get("C") is None and wrapper is None:
                tag=b"\x04"+get("-")
            frame(code,f"at_catalogue_wrapper(args: {body}, cuts: after.as_slice(), target: {literal(target)}, edit dst: buf.as_mut_slice()",tag)
            if get("A") is not None:
                frame(code,f"at_catalogue_archive_path(workspace: {literal(root.encode())}, args: {raw}, cuts: cuts.as_slice(), directory_only: false, edit dst: buf.as_mut_slice()",b"\0"+get("A"))
            if get("C") is not None:
                phase=0
                observed=0
                for k,v in data:
                    if k not in "CR+-": continue
                    if k=="C": want=1 if phase==0 else 3
                    elif k=="R": want=2
                    elif k=="+": want=4
                    elif v==b"command failed": want=6
                    else: want=5
                    code.append(f"\tif at_catalogue_compile(phase: {phase}, observed: {observed})!={want}: return false")
                    if want==5:
                        n=len(v)
                        call=f'at_catalogue_compile_error(phase: {phase}, error: b"reset denied", edit dst: buf.as_mut_slice()'
                        code.extend([f"\tfor j in 0..<{n}:", "\t\tbuf[j]=91",
                                     f"\t\tif {call}.take_mut(j))!={n} or buf[j]!=91: return false",
                                     f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(v)}): return false"])
                    if k=="C": observed={b"n":0,b"b":1,b"f":2,b"e":3}[v]
                    if k=="R":
                        assert v==target
                        observed=3 if script=="fr" else 0
                    phase=want
        code.append("\treturn true\n")
        yield "\n".join(code)
    yield '''pub fn test_at_compile_invalid() -> bool:
	facets fuel
	var cuts: FixedArray[u32,2]=fixed_new()
	var buf: FixedArray[u8,64]=fixed_new()
	var index: FixedArray[u32,1]=fixed_new()
	if at_catalogue_option(args: b"", cuts: cuts.as_slice(), config: false, edit index: index.as_mut_slice().take_mut(0), edit dst: buf.as_mut_slice())!=0: return false
	if at_catalogue_option(args: b"a", cuts: cuts.as_slice(), config: true, edit index: index.as_mut_slice(), edit dst: buf.as_mut_slice())!=0: return false
	if at_catalogue_wrapper(args: b"a", cuts: cuts.as_slice(), target: b"", edit dst: buf.as_mut_slice())!=0: return false
	for p in 0..<7:
		if p==0 or p>=4:
			if at_catalogue_compile_error(phase: p, error: b"", edit dst: buf.as_mut_slice())!=0: return false
		for v in 0..<6:
			if p>=4 or v>=4 or (p==0 and v!=0) or (p==2 and v!=0 and v!=3):
				if at_catalogue_compile(phase: p, observed: v)!=0: return false
	return true
'''

    # Standalone ABI callers may provide a raw option array without the
    # trailing message format inserted by compile_archive. Replay the
    # observed wrapper directory at the last legal two-word option.
    rows=[json.loads(row) for row in vectors.read_text().splitlines()]
    _,_,_,events=next(r for r in rows if r[1]=="" and r[2][-2:-1]==["x"])
    dest=bytes.fromhex(next(e[1:] for e in events if e.startswith("W")))
    release="toolchain/device/release.toml"
    code=["pub fn test_at_compile_option_end() -> bool:","\tfacets fuel","\tvar buf: FixedArray[u8,64]=fixed_new()"]
    for i,args in enumerate([["--config"],["x","--config"],["--config",release],["--config="+release]]):
        raw=pack(args,f"term{i}",code)
        frame(code,f'at_catalogue_wrapper(args: {raw}, cuts: term{i}.as_slice(), target: b"x", edit dst: buf.as_mut_slice()',
              b"\0" if i<2 else b"\1"+dest)
    yield "\n".join(code)+"\n\treturn true\n"
