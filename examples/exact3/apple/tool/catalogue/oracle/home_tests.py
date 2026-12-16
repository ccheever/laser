"""Freeze request comparisons from the pinned methods with filesystem doubles."""
import json,os,shutil,subprocess
from pathlib import Path
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"home_vectors.jsonl"


def inputs():
    for home,work in [(b"/alias",b"/ws"),(b"/home",b"/ws"),(b"/live/.cargo",b"/x/y"),(b"/.cargo",b"/"),
                      (b"/a/.cargo",b"/a/./b//."),(b".cargo",b"x"),(b".cargo",b""),(b"x/.cargo",b"x/"),
                      (b"./.cargo",b"./x"),(b"a/b/.cargo",b"a/./b/.."),(b"/other",b"/a/b/c"),
                      (b"/a//./b/.cargo",b"/a/b"),(b"/d/.cargo/x",b"/d"),(b"",b"/x"),(b"/a/.cargo",b"/a/../b")]:
        yield "ancestor",home,work,0
    for mode in ["none","pinned","root","frozen","parent","source","write","protect","watch","shared","empty","missing","ok"]:
        yield mode,b"/a/home",b"/a/work",3
    for home,work,count in [(b"/",b"/work",0),(b"/abc",b"/tmp/",1),(b"rel",b"work",2),(b"/z/./home",b"//z/work/.",0),
                            (b"./c/",b"./work",1),(b"/h/config",b"/h/",2),(b"/a/b",b"/work",0)]:
        yield "ok",home,work,count
    yield "missing",b"/a/home",b"/a/work",0


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    i=src.index("fn ancestor_cargo_dir(")
    f=src.index("    pub(super) fn freeze_cargo_home(")
    code=src[i:src.index("\n}",i)+2]+"\nimpl ReadFiles {\n"+src[f:src.index("\n    }",f)+6]+"\n}\n"
    for a,b,n in [("link.symlink_metadata()","metadata(&link)",3),("std::os::unix::fs::symlink(","symlink(",3),
                  ("source.is_dir()","directory(source)",1)]:
        assert code.count(a)==n
        code=code.replace(a,b)
    (work/"home_original.rs").write_text(code)
    shutil.copyfile(Path(__file__).with_name("home_reference.rs"),work/"home_reference.rs")
    subprocess.run(["rustc","--edition=2021","home_reference.rs","-o","home_reference"],cwd=work,check=True)
    rows=[]
    for mode,home,base,n in inputs():
        trace=subprocess.check_output([work/"home_reference",mode,home,base,str(n)],cwd=work,text=True).splitlines()
        rows.append(json.dumps([mode,home.hex(),base.hex(),n,trace]))
    return "".join(row+"\n" for row in rows)


def truth(x):return str(bool(x)).lower()


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        mode,home,work,count,events=json.loads(line)
        home,work=bytes.fromhex(home),bytes.fromhex(work)
        code=[f"pub fn test_at_home_{i}() -> bool:","\tfacets fuel","\tvar buf: FixedArray[u8,160]=fixed_new()"]
        def check(expr):
            code.append("\tif "+expr+": return false")
        def emit(call,want):
            n=len(want)
            if n:
                check(f"{call}.take_mut({n-1}))!={n}")
            check(f"{call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(want)})")
        def path(role,base,name,want):
            emit(f"at_freeze_path(role: {role}, base: {literal(base)}, name: {literal(name)}, edit dst: buf.as_mut_slice()",want)
        def pop(label):
            event=events.pop(0).split(" ")
            assert event[0]==label,(label,event)
            return [bytes.fromhex(s) for s in event[1:]]
        last=events.pop()
        if mode=="ancestor":
            _,workspace=pop("canonical")
            _,target=pop("canonical")
            idx=0
            while events:
                p,resolved=pop("canonical")
                emit(f"at_home_candidate(workspace: {literal(workspace)}, index: {idx}, edit dst: buf.as_mut_slice()",p)
                check(f"at_home_matches(target: {literal(target)}, candidate: {literal(resolved)})!={truth(not events and last.startswith('ok '))}")
                idx+=1
            if last=="none":
                check(f"at_home_candidate(workspace: {literal(workspace)}, index: {idx}, edit dst: buf.as_mut_slice())!= -1")
            else: assert last=="ok "+target.hex()
            yield "\n".join(code)+"\n\treturn true\n"
            continue
        code+=["\tvar pos: FixedArray[u32,1]=fixed_new()","\tpos[0]=42"]
        def step(phase,result,action,index=None):
            call=f"at_freeze_step(phase: {phase}, result: {result}, count: {count}, present: {truth(mode!='none')}, ancestor: {truth(mode=='pinned')}, edit slot: pos.as_mut_slice())"
            check(f"{call}!={action}"+(f" or pos[0]!={index}" if index is not None else ""))
        def refusal(phase):
            step(phase,0,phase+20)
            assert not events and last.startswith("error ")
            emit(f'at_freeze_error(issue: {phase+20}, detail: b"failure", edit dst: buf.as_mut_slice()',last[6:].encode())
        def entries(parent,base):
            phase=5 if parent else 8
            step(phase,2,phase)
            while events and events[0].startswith("entry "):
                step(phase,1,phase)
                p,=pop("entry")
                name=p.rsplit(b"/",1)[-1]
                call=f"at_freeze_link(parent: {truth(parent)}, name: {literal(name)}, path: {literal(p)}, work: {literal(work)}, exists: "
                seen=events and events[0].startswith("metadata ")
                check(call+"false)!="+truth(seen))
                check(call+"true)")
                if seen:
                    _,raw,exists=events.pop(0).split()
                    dest=bytes.fromhex(raw)
                    path(phase,base,name,dest)
                    if exists=="0": assert pop("link")==[p,dest]
            step(phase,0,phase+1)
        step(0,1,{"none":1,"pinned":2}.get(mode,3),0)
        if mode in ("none","pinned"):
            assert not events and last==("none" if mode=="none" else "ok "+b"/watched".hex())
        else:
            root,=pop("root")
            path(3,work,b"",root)
            if mode=="root":refusal(3)
            else:
                step(3,1,4)
                if events[0].startswith("parent "):
                    parent,=pop("parent")
                    path(4,home,b"",parent)
                    if mode=="parent":step(4,0,6)
                    else:
                        step(4,1,5)
                        entries(True,root)
                else:
                    check(f'at_freeze_path(role: 4, base: {literal(home)}, name: b"", edit dst: buf.as_mut_slice())!= -1')
                    step(4,0,6)
                frozen,=pop("frozen")
                path(6,root,b"",frozen)
                if mode=="frozen":refusal(6)
                else:
                    step(6,1,7)
                    assert pop("source")==[home]
                    if mode=="source":step(7,0,9)
                    else:
                        step(7,1,8)
                        entries(False,frozen)
                    assert pop("directory")==[home]
                    if mode=="missing":step(9,0,11 if count else 14,0)
                    else:
                        step(9,1,10,0)
                        for j in range(3):
                            _,raw,exists=events.pop(0).split()
                            dest=bytes.fromhex(raw)
                            path(10+j,frozen,b"",dest)
                            if exists=="0":
                                src,link=pop("link")
                                assert link==dest
                                path(10+j,home,b"",src)
                            step(10,1,10 if j<2 else 11 if count else 14,(j+1)%3)
                    for j in range(count):
                        assert pop("bytes")==[[b"first",b"",b"\0\xff"][j]]
                        file,=pop("write")
                        path(13,frozen,[b"config",b"config.toml",b"config"][j],file)
                        if mode=="write":
                            refusal(11)
                            break
                        step(11,1,12)
                        check(f"at_freeze_mode()!={events.pop(0).split()[1]}")
                        assert pop("protect")==[file]
                        if mode=="protect":
                            refusal(12)
                            break
                        step(12,1,13)
                        assert pop("watch")==[file]
                        if mode=="watch":
                            refusal(13)
                            break
                        step(13,1,11 if j+1<count else 14,j+1)
                    if not last.startswith("error"):assert last=="ok "+frozen.hex()
        assert not events
        yield "\n".join(code)+"\n\treturn true\n"
    yield '''pub fn test_at_home_invalid() -> bool:
	facets fuel
	var slot: FixedArray[u32,1]=fixed_new()
	var buf: FixedArray[u8,1]=fixed_new()
	for i in 0..<35:
		if i<3 or i>13 or i==7 or i==9:
			if at_freeze_path(role: i, base: b"", name: b"", edit dst: buf.as_mut_slice())!= -2: return false
		if i!=23 and i!=26 and i!=31 and i!=32 and i!=33:
			if at_freeze_error(issue: i, detail: b"", edit dst: buf.as_mut_slice())!=0: return false
		if i!=0:
			if at_freeze_step(phase: i, result: 3, count: 1, present: true, ancestor: false, edit slot: slot.as_mut_slice())!=0: return false
		if i==1 or i==2 or i>13:
			if at_freeze_step(phase: i, result: 1, count: 1, present: true, ancestor: false, edit slot: slot.as_mut_slice())!=0: return false
	if at_freeze_step(phase: 13, result: 1, count: 0, present: true, ancestor: false, edit slot: slot.as_mut_slice())!=0: return false
	return at_freeze_step(phase: 0, result: 1, count: 1, present: true, ancestor: true, edit slot: slot.as_mut_slice().take_mut(0))==0
'''
    yield '''pub fn test_at_home_completion_domain() -> bool:
	facets fuel
	var slot: FixedArray[u32,1]=fixed_new()
	for phase in 1..<14:
		if phase!=5 and phase!=8:
			if at_freeze_step(phase:, result: 2, count: 1, present: true, ancestor: false, edit slot: slot.as_mut_slice())!=0: return false
	return true
'''
