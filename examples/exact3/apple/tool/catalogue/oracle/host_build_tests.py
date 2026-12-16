"""Replay the original command sequence with a scripted metadata and OS provider."""
from pathlib import Path
import json,os,shutil,subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"host_build_vectors.jsonl"


def harvest(work):
    src=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    code=(src/"catalogue.rs").read_text()
    release=next(l for l in (src/"catalogue_recipe.rs").read_text().splitlines() if "const RELEASE_CONFIG:" in l)
    original=release+"\n"+code[code.index("fn cargo_options_end("):code.index("pub(super) fn force_build_directory(")]
    original+=code[code.index("pub(crate) fn device_cargo("):code.index("/// The examples recipe")]
    (work/"host_build_original.rs").write_text(original.replace("pub(super) ",""))
    shutil.copyfile(Path(__file__).with_name("host_build_reference.rs"),work/"host_build_reference.rs")
    subprocess.run(["rustc","--edition=2021","host_build_reference.rs","-o","host_build_reference"],cwd=work,check=True)
    rows=[]
    for target in ["","/","/cache","a with spaces","a///","a/./b","é/🌱","--","MISSING"]:
        for fail in (range(-1,14) if target=="/cache" else [-1]):
            output=subprocess.check_output([work/"host_build_reference",target,str(fail)],text=True,cwd=work)
            rows.append(json.dumps([target,fail,output.splitlines()]))
    return "".join(row+"\n" for row in rows)


def cases():
    for num,line in enumerate(vectors.read_text().splitlines()):
        target,fail,trace=json.loads(line)
        final=trace.pop()
        code=[f"pub fn test_at_host_build_{num}() -> bool:","\tfacets fuel","\tvar dst: FixedArray[u8,96]=fixed_new()",
              f"\tlet target={literal(target.encode())}"]
        def next_(phase,count,ok,answer):
            code.append(f"\tif at_host_build_next(phase: {phase}, completed: {count}, ok: {str(ok).lower()})!={answer}: return false")
        def expect(call,value):
            n=len(value)
            if n:code.append(f"\tif {call}.take_mut({n-1}))!={n}: return false")
            code.append(f"\tif {call}.take_mut({n}))!={n} or not dst.as_slice().eq_at(0,{literal(value)}): return false")
        def words(row,argv):
            for j,arg in enumerate(argv):
                expect(f"at_host_build_word(row: {row}, field: {j}, target:, edit dst: dst.as_mut_slice()",arg)
            code.append(f"\tif at_host_build_word(row: {row}, field: {len(argv)}, target:, edit dst: dst.as_mut_slice())!=-1: return false")
        count=ran=0
        next_(0,0,True,1)
        built=[]
        for i,event in enumerate(trace):
            name,*args=event.split(" ")
            args=[bytes.fromhex(w) for w in args]
            ok=i!=fail
            phase={"metadata":1,"read":5,"publish":6,"configure":7,"run":9,"artifacts":10}[name]
            if name=="metadata": words(0,args)
            if name=="read":next_(4,count,True,5)
            if name=="publish":
                path=args[0]
                if not target.startswith("/"):path=path.removeprefix(b"/w/")
                expect("at_host_build_path(action: 3, base: target, edit dst: dst.as_mut_slice()",path)
            if name=="configure":
                count+=1
                words(count,args)
                built.append(args)
            if name=="run":
                before=built[ran].copy()
                before.insert(before.index(b"--") if b"--" in before else len(before),b"--message-format=json")
                assert before==args
                ran+=1
            if name=="artifacts":assert args==[row[2] for row in built]
            answer=phase+1
            if phase==7 and count<3:answer=4
            if phase==9 and ran<3:answer=9
            next_(phase,ran if phase>=9 else count,ok,answer if ok else 12)
            if not ok:assert final=="error failed" and i==len(trace)-1
            if phase==1 and ok:
                missing=target=="MISSING"
                next_(2,0,not missing,13 if missing else 3)
                if missing:expect("at_host_build_path(action: 13, base: target, edit dst: dst.as_mut_slice()",final.removeprefix("error ").encode())
                else:next_(3,0,True,4)
            if phase==7 and count==3 and ok:next_(8,0,True,9)
        yield "\n".join(code+["\treturn true\n"])
    yield '''pub fn test_at_host_build_boundary() -> bool:
	var dst: FixedArray[u8,1]=fixed_new()
	if at_host_build_word(row: 4, field: 0, target: b"", edit dst: dst.as_mut_slice())!=-1: return false
	if at_host_build_next(phase: 11, completed: 0, ok: true)!=0: return false
	if at_host_build_next(phase: 7, completed: 4, ok: true)!=0: return false
	return at_host_build_path(action: 12, base: b"", edit dst: dst.as_mut_slice())==-1
'''
    yield '''pub fn test_at_host_build_initial_request() -> bool:
	// There is no completion at entry. Ignore both unused fields.
	if at_host_build_next(phase: 0, completed: 0, ok: false)!=1: return false
	return at_host_build_next(phase: 0, completed: 4, ok: true)==1
'''
