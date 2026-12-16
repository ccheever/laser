"""Compare path classification, watched inputs and loaded configuration coverage."""
from pathlib import Path
import json
import os
import shutil
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"read_policy_vectors.jsonl"


def inputs():
    for p in [b"",b"/",b".",b"..",b"/src",b"/.cargo/config",b"/.cargo//config.toml/.",
              b".cargo/config",b"/a/./.cargo/./config",b"/a/cargo/config",b"config",b"config.toml",
              b"/config",b"//config",b"config.lock",b".cargo/config.toml2",b".cargo/Config",
              b"/a/.cargo/config/..",b"/a/toolchain/device/release.toml",b"toolchain//device/./release.toml",
              b"/a/toolchain/dev/release.toml",b"toolchain/device/release.toml/x",b"release.toml",b".cargo/\xff"]:
        yield "read",0,[p]
    for cargo in [b"",b"/",b"/home",b"/a/.cargo",b"dir",b"/\xff"]:
        for file in [b"config",b"config.toml",b"other"]:
            p=cargo+b"/"+file if cargo else file
            for tail in [[],[b"ancestor"]]:
                yield "read",0,[p,cargo,*tail]
            yield "read",0,[p,b"/other"]
    for step in (1,2,3):
        yield "read",step,[b"/.cargo/config"]
    for step in (1,2):
        yield "read",step,[b"/home/config",b"/home"]
    for i in range(9):
        yield "check",i,[]
    for keyed,loaded in [
        ([],[]),([],[b"config"]),([b"config"],[b"config"]),([b"config"],[b"./config"]),
        ([b"/",b".",b""],[b".",b"/",b""]),([b"/real/x"],[b"/alias/x"]),
        ([b"/alias//./x/."],[b"/real/x",b"/alias/x",b"/real/y",b"/real/z"]),
        ([b"/real/.."],[b"/alias/.."]),([b"/alias/.."],[b"/alias/.."]),
        ([b"/real/x/y"],[b"/alias/x/y"]),([b"/a/b"],[b"//a/./b"]),
        ([b"/root/relative/a"],[b"relative/a"]),([b"relative/a"],[b"/root/relative/a"]),
        ([b"relative/a"],[b"/root/relative/a1"]),([b"/a",b"/alias/x"],[b"/real/x",b"/a"]),
        ([b"/a",b"/a",b"/b"],[b"/b",b"/a",b"/c"]),([b"/real/\xff"],[b"/alias/\xff"]),
        ([b"/x"],[b"/\xff",b"/alias/x"]),([b"one"],[b"one/two"]),([b""],[b"."]),
        ([b"/a"],[b"a"]),([b"../config"],[b"../config/"]),([b"/.cargo/config.toml"],[b"/.cargo/config"]) ]:
        yield "keys",len(keyed),keyed+loaded


def harvest(work):
    build=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    source=(build/"catalogue.rs").read_text()
    body=(build/"catalogue_recipe.rs").read_text().splitlines()[0]+"\nimpl ReadFiles {\n"
    for sig in ["read(&self, path:","configured(&self,","unchanged(&self)"]:
        start=source.index("    pub(super) fn "+sig)
        body+=source[start:source.index("\n    }",start)+6]+"\n"
    assert body.count("let normal = |path: &Path| match")==1
    body=body.replace("let normal = |path: &Path| match",'let normal = |path: &Path| { let result=match')
    body=body.replace("        let snapshot = self.snapshot.borrow();",
                      '        record("normal",&result); result };\\n        let snapshot = self.snapshot.borrow();'.replace("\\n","\n"))
    (work/"read_original.rs").write_text(body+"}\n")
    shutil.copyfile(Path(__file__).with_name("read_policy_reference.rs"),work/"read_policy_reference.rs")
    subprocess.run(["rustc","--edition=2021","read_policy_reference.rs","-o","read_policy_reference"],cwd=work,check=True)
    rows=[]
    for mode,n,args in inputs():
        events=subprocess.check_output([work/"read_policy_reference",mode,str(n),*args],cwd=work,text=True).splitlines()
        rows.append(json.dumps([mode,n,[a.hex() for a in args],events]))
    return "".join(row+"\n" for row in rows)


def emit(code,call,data):
    n=len(data)
    if n:
        code.extend([f"\tfor j in 0..<{n}:","\t\tbuf[j]=123",
                     f"\t\tif {call}.take_mut(j))!={n} or buf[j]!=123: return false"])
    code.append(f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(data)}): return false")


def cases():
    classified={}
    for i,line in enumerate(vectors.read_text().splitlines()):
        mode,n,encoded,events=json.loads(line)
        args=list(map(bytes.fromhex,encoded))
        code=[f"pub fn test_at_reads_{i}() -> bool:","\tfacets fuel"]
        if mode=="read":
            status,detail=events.pop().split(":",1)
            if n==0:
                assert status=="ok"
                classified[tuple(encoded)]=int(any(v.startswith("chain:") for v in events))+2*int(any(v.startswith("frozen:") for v in events))
            else:
                assert status=="error" and detail==events[-1].split(":")[0]+" failed"
            action=classified[tuple(encoded)]
            home=literal(args[1] if len(args)>1 else b"")
            code.append(f"\tlet action=at_catalogue_read_action(path: {literal(args[0])}, home: {home}, present: {str(len(args)>1).lower()}, ancestor: {str(len(args)>2).lower()})")
            code.append(f"\tif action!={action}: return false")
            phase=0
            for event in events:
                op,value=event.split(":",1)
                request={"watch":1,"read":2,"chain":3,"frozen":4}[op]
                if op=="frozen":assert value.encode()==args[0].split(b"/")[-1]
                else:assert value==encoded[0]
                code.append(f"\tif at_catalogue_read_step(phase: {phase}, action:, ok: true)!={request}: return false")
                phase=request
            code.append(f"\treturn at_catalogue_read_step(phase: {phase}, action:, ok: {str(status=='ok').lower()})=={5 if status=='ok' else 6}")
            yield "\n".join(code)+"\n"
            continue
        code.append("\tvar buf: FixedArray[u8,160]=fixed_new()")
        status,detail=events.pop().split(":",1)
        if mode=="check":
            phase=0
            observed=1
            for e in events:
                name,value=e.split(":")
                action=1 if name=="dirs" else 2
                code.append(f"\tif at_catalogue_unchanged(phase: {phase}, observed: {observed})!={action}: return false")
                phase=action
                observed=int(value)
            want=7 if status=="ok" else 6 if observed==2 else 4 if phase==1 else 5
            code.append(f"\tif at_catalogue_unchanged(phase: {phase}, observed: {observed})!={want}: return false")
            if want in (4,6):
                value=b"directory failed" if want==4 else b"directory" if phase==1 else b"file"
                emit(code,f"at_catalogue_read_error(issue: {want}, detail: {literal(value)}, edit dst: buf.as_mut_slice()",detail.encode())
        else:
            keys=b""
            code.append("\tvar cursor: FixedArray[u32,1]=fixed_new()")
            code.append("\tcursor[0]=42")
            def advance(phase,result,request,slot):
                code.append(f"\tif at_catalogue_key_step(phase: {phase}, observed: {result}, loaded: {len(args)-n}, edit cursor: cursor.as_mut_slice())!={request} or cursor[0]!={slot}: return false")
            advance(0,0,1,0)
            if not n:advance(1,0,2 if args else 3,0)
            code.append(f"\tvar cuts: FixedArray[u32,{n+1}]=fixed_new()")
            j=0
            while events:
                raw=literal(args[j])
                call=f"at_catalogue_key_path(phase: 1, path: {raw}, canonical: b\"\", edit dst: buf.as_mut_slice()"
                if events[0].startswith("parent:"):
                    emit(code,call,bytes.fromhex(events.pop(0)[7:]))
                else:code.append(f"\tif {call})!= -1: return false")
                valid=events[0].startswith("canonical:")
                parent=events.pop(0).split(":",1)[1].encode() if valid else b""
                event=events.pop(0)
                assert event.startswith("normal:")
                normalized=bytes.fromhex(event[7:])
                emit(code,f"at_catalogue_key_path(phase: {2 if valid else 3}, path: {raw}, canonical: {literal(parent)}, edit dst: buf.as_mut_slice()",normalized)
                if j<n:
                    advance(1,1,1,0)
                    if j+1==n:advance(1,0,2 if len(args)>n else 3,0)
                    keys+=normalized
                    code.append(f"\tcuts[{j+1}]={len(keys)}")
                else:
                    missing=status=="error" and not events
                    code.append(f"\tif at_catalogue_key_lookup(data: {literal(keys)}, cuts: cuts.as_slice(), query: {literal(normalized)})!={2 if missing else 1}: return false")
                    advance(2,2 if missing else 1,4 if missing else 2 if j+1<len(args) else 3,j-n if missing else j+1-n)
                    if missing:
                        emit(code,f"at_catalogue_read_error(issue: 8, detail: {literal(args[j].decode(errors='replace').encode())}, edit dst: buf.as_mut_slice()",detail.encode())
                j+=1
            assert j>=n
            if not j:code.append('\tif at_catalogue_key_lookup(data: b"", cuts: cuts.as_slice(), query: b"")!=2: return false')
        yield "\n".join(code)+"\n\treturn true\n"
    yield '''pub fn test_at_read_completions() -> bool:
	facets fuel
	var pos: FixedArray[u32,1]=fixed_new()
	if at_catalogue_read_step(phase: 5, action: 0, ok: true)!=0: return false
	if at_catalogue_read_step(phase: 0, action: 4, ok: true)!=0: return false
	if at_catalogue_read_step(phase: 2, action: 3, ok: true)!=3: return false
	if at_catalogue_read_step(phase: 3, action: 3, ok: true)!=4: return false
	if at_catalogue_read_step(phase: 4, action: 3, ok: true)!=5: return false
	if at_catalogue_read_step(phase: 4, action: 2, ok: false)!=6: return false
	if at_catalogue_key_step(phase: 0, observed: 0, loaded: 0, edit cursor: pos.as_mut_slice().take_mut(0))!=0: return false
	if at_catalogue_key_step(phase: 1, observed: 2, loaded: 0, edit cursor: pos.as_mut_slice())!=0: return false
	if at_catalogue_key_step(phase: 2, observed: 0, loaded: 1, edit cursor: pos.as_mut_slice())!=0: return false
	if at_catalogue_key_step(phase: 3, observed: 1, loaded: 1, edit cursor: pos.as_mut_slice())!=0: return false
	pos[0]=4294967295
	return at_catalogue_key_step(phase: 2, observed: 1, loaded: 4294967295, edit cursor: pos.as_mut_slice())==0
'''
    yield '''pub fn test_at_read_protocol() -> bool:
	facets fuel
	var buf: FixedArray[u8,8]=fixed_new()
	var cuts: FixedArray[u32,2]=fixed_new()
	if at_catalogue_key_lookup(data: b"a", cuts: cuts.as_slice(), query: b"")!=0: return false
	for i in 0..<10:
		if i!=4 and i!=6 and i!=8:
			if at_catalogue_read_error(issue: i, detail: b"", edit dst: buf.as_mut_slice())!=0: return false
		if i!=1 and i!=2 and i!=3:
			if at_catalogue_key_path(phase: i, path: b"x", canonical: b"", edit dst: buf.as_mut_slice())!= -2: return false
		for v in 0..<4:
			if i>2 or v>2 or (i==0 and v!=1):
				if at_catalogue_unchanged(phase: i, observed: v)!=0: return false
	return true
'''
    yield '''pub fn test_at_read_exact_parent() -> bool:
	facets fuel
	var cuts: FixedArray[u32,2]=fixed_new()
	cuts[1]=4
	if at_catalogue_read_action(path: b"/h/sub/config", home: b"/h", present: true, ancestor: false)!=0: return false
	if at_catalogue_read_action(path: b"/h/.cargo/config", home: b"/h", present: true, ancestor: false)!=1: return false
	if at_catalogue_key_lookup(data: b"/d/f", cuts: cuts.as_slice(), query: b"/d")!=2: return false
	if at_catalogue_key_lookup(data: b"/d/f", cuts: cuts.as_slice(), query: b"")!=2: return false
	return at_catalogue_key_lookup(data: b"/d/f", cuts: cuts.as_slice(), query: b"/") == 2
'''
