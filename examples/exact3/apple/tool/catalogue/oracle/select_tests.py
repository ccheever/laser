"""Build the original catalogue around an observed, deterministic Inputs provider."""
from pathlib import Path
import json,os,shutil,subprocess
from recipe_tests import literal
from projections import selected

vectors=Path(__file__).resolve().parent/"select_vectors.jsonl"


def providers():
    return selected(Path("../catalogue_inputs/keys.lsrk").read_text(),"at_ci_bytes at_catalogue_frame")


def inputs():
    a=["-p","beta-one","--target","x","--target-dir","out"]
    b=["--target","y","-p","alpha","--target-dir","out/cache"]
    c=["--","-p","beta-one","--target","x","--target-dir","/other"]
    for i,recipes in enumerate([[],[[]],[["-p"]],[["-p","a"]],[["-p","a"],[]],
                               [["-p","a","--target","b"]],[a],[b],[a,b],[b,a],[a,b,a],[a,c,b],
                               [a,["--target","t","-p","z"]],[["-p","","--target","","--target-dir",""]],
                               [a+["-p","q","--target","more"]],[a,b,c]*3]):
        for sim in (False,True):
            yield sim,["","/","/root","/root/","rel","/root//a","π"][i%7],recipes


def harvest(work):
    tree=Path(os.environ["RUST_TREE"])
    build=tree/"apple/tool/src/build"
    src=(build/"catalogue.rs").read_text()
    other=(build/"catalogue_inputs.rs").read_text()
    def body(s,signature):
        start=s.index(signature)
        return s[start:s.index("\n}",start)+2]+"\n"
    code=src[src.index("const SKELIOS:"):src.index("const PRIVATE_STAMP:")]
    for name in ("names(","directory(","flag<","package(","recipe_target(","archive_path(","archive_directory("):
        code+=body(src,"fn "+name)
    code+=body(src,"struct Entry {")+body(src,"struct Catalogue {")
    start=src.index("    fn load_recipes(")
    code+="impl Catalogue {\n"+src[start:src.index("\n    }",start)+6]+"\n}\n"
    (work/"select_original.rs").write_text(code)
    (work/"frame_original.rs").write_text(body(other,"pub(super) fn frame("))
    shutil.copyfile(Path(__file__).with_name("select_reference.rs"),work/"select_reference.rs")
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/"cargo"))
    subprocess.run(["cargo","build","--jobs","1","--locked","--offline","-p","sha2@0.10.9"],cwd=tree,env=env,check=True)
    lib=work/"cargo/debug"
    locations=sorted({p.parent for p in lib.rglob("*.rlib")})
    search=[arg for d in locations for arg in ("-L","dependency="+str(d))]
    subprocess.run(["rustc","--edition=2021","select_reference.rs","-o","select_reference",
                    "--extern","sha2="+str(lib/"libsha2.rlib"),*search],cwd=work,check=True)
    rows=[]
    for sim,root,recipes in inputs():
        args=[v for row in recipes for v in [str(len(row)),*row]]
        trace=subprocess.check_output([work/"select_reference",str(int(sim)),root,*args],cwd=work,text=True).splitlines()
        rows.append(json.dumps([sim,root,recipes,trace]))
    return "".join(r+"\n" for r in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        sim,root,recipes,events=json.loads(line)
        code=[f"pub fn test_at_select_{i}() -> bool:","\tfacets fuel","\tvar pos: FixedArray[u32,1]=fixed_new()",
              "\tpos[0]=49","\tvar buf: FixedArray[u8,180]=fixed_new()"]
        def label(role,want,key=b""):
            call=f"at_catalogue_label(role: {role}, simulator: {str(sim).lower()}, root: {literal(root.encode())}, key: {literal(key)}, edit dst: buf.as_mut_slice()"
            n=len(want)
            code.append(f"\tif {call}.take_mut({n-1}))!={n}: return false")
            code.append(f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(want)}): return false")
        def step(phase,request,idx,status=0):
            code.append(f"\tif at_catalogue_load_step(phase: {phase}, selection: {status}, count: {len(recipes)}, edit index: pos.as_mut_slice())!={request} or pos[0]!={idx}: return false")
        for role,name in enumerate(events.pop(0).split()[1:],1):
            label(role,name.encode())
        for key in (b"name/x",b"/replace",b""):
            label(5,bytes.fromhex(events.pop().split()[1]),key)
        step(0,1,0)
        if events[0].startswith("error"):
            error=events.pop()[6:]
            issue=1 if error.endswith("package") else 2
            step(1,issue+6,0,issue)
            label(5+issue,error.encode())
        else:
            assert events.pop(0).startswith("inputs ")
            step(1,2,0)
            while events[0].startswith(("package ","target ")):events.pop(0)
            step(2,3 if recipes else 5,0)
            keys=b""
            code.append(f"\tvar cuts: FixedArray[u32,{len(recipes)+1}]=fixed_new()")
            for j in range(len(recipes)):
                if events[0].startswith("error "):break
                step(3,4,j)
                k=events.pop(0)
                assert k.startswith("key ")
                keys+=k[4:].encode()
                code.append(f"\tcuts[{j+1}]={len(keys)}")
                step(4,5 if j+1==len(recipes) else 3,j+1)
            if events[0].startswith("error "):
                assert events.pop(0)=="error archive recipe lacks its directory"
            else:
                result=events.pop(0).split()[1].encode()
                call=f"at_catalogue_entries_digest(keys: {literal(keys)}, cuts: cuts.as_slice(), edit dst: buf.as_mut_slice()"
                code.append(f"\tif {call}.take_mut(63))!= -64: return false")
                code.append(f"\tif {call}.take_mut(64))!=64 or not buf.as_slice().eq_at(0,{literal(result)}): return false")
                step(5,6,len(recipes))
                label(5,bytes.fromhex(events.pop(0).split()[1]),result)
                label(4,bytes.fromhex(events.pop(0).split()[1]))
        assert not events
        yield "\n".join(code)+"\n\treturn true\n"
    yield '''pub fn test_at_select_protocol() -> bool:
	facets fuel
	var buf: FixedArray[u8,1]=fixed_new()
	var slot: FixedArray[u32,1]=fixed_new()
	for i in 0..<10:
		if i==0 or i>7:
			if at_catalogue_label(role: i, simulator: false, root: b"", key: b"", edit dst: buf.as_mut_slice())!=0: return false
		if i==3 or i==4 or i>5:
			if at_catalogue_load_step(phase: i, selection: 0, count: 0, edit index: slot.as_mut_slice())!=0: return false
	if at_catalogue_load_step(phase: 0, selection: 0, count: 0, edit index: slot.as_mut_slice().take_mut(0))!=0: return false
	if at_catalogue_load_step(phase: 1, selection: 3, count: 1, edit index: slot.as_mut_slice())!=0: return false
	return at_catalogue_entries_digest(keys: b"x", cuts: slot.as_slice(), edit dst: buf.as_mut_slice())==0
'''
    # Use the same size expression with scalar lengths so both sides
    # of the 32-bit boundary are executable without a four GiB fixture.
    source=Path("select.lsrk").read_text()
    body=source[source.index("pub fn at_catalogue_entries_digest("):source.index("// Roles 1 platform")]
    arithmetic=body[body.index("\tlet version="):body.index("\tvar stream:")]
    arithmetic=arithmetic.replace("keys.len","bytes").replace("cuts.len","ends")
    size='fn select_required(bytes, ends: u32) -> i64:\n'+arithmetic+'\treturn as_i64(size)\n'
    # Cap either the first or the second frame, then the digest output.
    limits=[]
    for n in (1,26,31):
        copy=body.replace("pub fn at_catalogue_entries_digest(",f"fn select_cap_{n}(")
        if n==31:copy=copy.replace("edit dst: hash.as_mut_slice()","edit dst: hash.as_mut_slice().take_mut(31)")
        else:copy=copy.replace("arena_new(as_u32(size))",f"arena_new({n})")
        limits.append(copy)
    yield size+"".join(limits)+'''pub fn test_at_select_limits() -> bool:
	facets fuel
	var buf: FixedArray[u8,96]=fixed_new()
	var cuts: FixedArray[u32,2]=fixed_new()
	cuts[1]=1
	if at_catalogue_entries_digest(keys: b"x", cuts: cuts.as_slice(), edit dst: buf.as_mut_slice())!=64: return false
	if select_required(bytes: 1, ends: 2)!=35: return false
	if select_required(bytes: 4294967269, ends: 1)!=4294967295: return false
	if select_required(bytes: 4294967270, ends: 1)!=0: return false
	if select_cap_1(keys: b"x", cuts: cuts.as_slice(), edit dst: buf.as_mut_slice())!=0: return false
	if select_cap_26(keys: b"x", cuts: cuts.as_slice(), edit dst: buf.as_mut_slice())!=0: return false
	if select_cap_31(keys: b"x", cuts: cuts.as_slice(), edit dst: buf.as_mut_slice())!=0: return false
	if at_catalogue_label(role: 5, simulator: false, root: b"a", key: b"/", edit dst: buf.as_mut_slice())!=1 or buf[0]!=47: return false
	let want=b"a/target/skelios/published/device/x"
	return at_catalogue_label(role: 5, simulator: false, root: b"a", key: b"x", edit dst: buf.as_mut_slice())==as_i64(want.len) and buf.as_slice().eq_at(0,want)
'''
