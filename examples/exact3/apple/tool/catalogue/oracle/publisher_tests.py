"""Compare catalogue publication requests and diagnostics to Rust with scripted I/O."""
import os,json,shutil,subprocess
from pathlib import Path
from recipe_tests import literal
from projections import selected

vectors=Path(__file__).resolve().parent/"publisher_vectors.jsonl"


def providers():
    return selected(Path("../shared/outcome.lsrk").read_text(),"AtRecipeOutcome at_outcome_new at_outcome_verify")


def inputs():
    for mode in ("ok","parent","lock","read","hit","jobs","fixed","bypass","handoff","keyed-handoff",
                 "time","open","pending","create","reset","run","none","copy_parent","outside","no-dir",
                 "no-name","restore","restored","compile","audit","verify_archive","commit","verify",
                 "stamp","activate","list","cleanup","older","two"):
        for sim in (False,True):
            yield mode,sim


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    code=src[src.index("const SKELIOS:"):src.index("pub(super) fn root_manifest_input(")]
    for name in ("fn names(","impl Entry {","fn flag<","fn package(","fn recipe_target(","fn archive_directory(",
                 "fn archive_path(","fn publish_with_compiler("):
        start=src.index(name)
        code+=src[start:src.index("\n}",start)+2]+"\n"
    for before,after in [("catalogue.directory.exists()","exists(&catalogue.directory)"),
                         ("std::time::SystemTime::now()","clock()"),("std::process::id()","83"),
                         ("root().join(scratch).read_dir()","enumerate(root().join(scratch))")]:
        assert code.count(before)==1
        code=code.replace(before,after)
    code=code.replace("eprintln!(","println!(")
    (work/"publisher_original.rs").write_text(code)
    shutil.copyfile(Path(__file__).with_name("publisher_reference.rs"),work/"publisher_reference.rs")
    subprocess.run(["rustc","--edition=2021","publisher_reference.rs","-o","publisher_reference"],cwd=work,check=True)
    rows=[]
    env=os.environ.copy()
    env.pop("EXACT_TEST_CATALOGUE_AUDIT",None)
    for mode,sim in inputs():
        trace=subprocess.check_output([work/"publisher_reference",mode,str(int(sim))],cwd=work,env=env,text=True).splitlines()
        rows.append(json.dumps([mode,sim,trace]))
    return "".join(r+"\n" for r in rows)


def truth(x):return str(bool(x)).lower()


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        mode,sim,trace=json.loads(line)
        code=[f"pub fn test_at_publisher_{i}() -> bool:","\tfacets fuel","\tvar buf: FixedArray[u8,180]=fixed_new()"]
        last=trace.pop()
        bypass=mode in ("bypass","handoff","time")
        handed=mode in ("handoff","keyed-handoff")
        private=bypass or mode=="audit"
        store=not bypass and mode!="open"
        hit=mode=="restored"
        audit=False
        def note(issue,text,first="failure",second=""):
            n=len(text.encode())
            call=f"at_publish_note(issue: {issue}, simulator: {truth(sim)}, first: {literal(first.encode())}, second: {literal(second.encode())}, edit dst: buf.as_mut_slice()"
            code.append(f"\tif {call}.take_mut({n-1}))!={n}: return false")
            code.append(f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(text.encode())}): return false")
        def recipe(phase,request,ok=True):
            code.append(f"\tif at_publish_recipe(phase: {phase}, store: {truth(store)}, bypass: {truth(bypass)}, ok: {truth(ok)}, hit: {truth(hit)}, unkeyable: {truth(audit)})!={request}: return false")
        requests=[(0,1)]
        def add(phase,ok=1):requests.append((phase,int(ok)))
        for event in trace:
            if event.startswith("op "):
                tag=event[3:]
                ok=tag!=mode
                phases={"parent":1,"lock":2,"exists":3,"read":4,"jobs":5,"open":7,"pending":9,"create":10,
                        "reset":11,"run":12,"verify":13,"time":14,"stamp":15,"activate":16,"list":17}
                if tag in phases:
                    if tag=="exists":ok=mode in ("read","hit")
                    if tag=="open" and mode=="fixed":add(5)
                    if tag=="run":ok=mode not in ("run","copy_parent","outside","no-dir","no-name","restore","compile","verify_archive","commit")
                    add(phases[tag],ok)
                    if tag=="list" and ok:
                        add(18,2)
                        add(18,2)
                elif tag in ("cleanup","older"):
                    add(18)
                    add(19,ok)
                elif tag in ("restore","local"):
                    recipe(0,1 if store else 2)
                    if not ok:recipe(1,30,False)
                    elif hit:recipe(1,5)
                elif tag=="compile":
                    recipe(12,30 if not ok else 15 if bypass else 13,ok)
                    if ok and not store and bypass:recipe(2,5)
                elif tag=="audit":
                    recipe(13,15 if ok else 14,ok)
                    audit=not ok
                    if ok and not store:recipe(2,5)
                elif tag=="force":recipe(11,12)
                elif tag=="verify_archive":
                    recipe(1,3)
                    recipe(3,4 if ok else 30,ok)
                elif tag=="commit":
                    recipe(4,5 if ok else 30,ok)
                    if mode=="two":hit=True
                else:assert tag=="copy_parent"
            elif "store bypassed:" in event:
                add(6)
                note(6,event,"external")
            elif "store is unavailable:" in event:
                add(8)
                note(8,event)
            elif " catalogue builds " in event:
                note(10,event,"rust/lib.a")
                if mode not in ("no-dir","no-name"):recipe(10,11 if bypass else 12)
            elif " stays local:" in event:
                note(14,event,"rust/lib.a","failure")
                recipe(14,15)
                recipe(1,5)
            elif event.startswith("cannot remove old"):
                note(20,event)
                add(20)
            elif " catalogue restored " in event:
                note(21,event,event.split()[-2])
                if mode!="list":add(18,0)
                add(21)
            else:assert event.startswith(("activate ","stamp ","compile ")),event
        terminal={"parent":31,"lock":31,"reset":32}.get(mode,30 if last.startswith("error") else 22)
        if terminal in (31,32):note(terminal,last[6:])
        if mode in ("no-dir","no-name","outside"):note({"no-dir":41,"no-name":42,"outside":43}[mode],last[6:])
        for (phase,observed), (want,_) in zip(requests,requests[1:]+[(terminal,1)]):
            code.append(f"\tif at_publish_next(phase: {phase}, result: {observed}, bypass: {truth(bypass)}, local: {truth(private)}, handed: {truth(handed)})!={want}: return false")
        yield "\n".join(code)+"\n\treturn true\n"
    yield '''pub fn test_at_publisher_invalid() -> bool:
	facets fuel
	var dst: FixedArray[u8,1]=fixed_new()
	for i in 0..<46:
		if i!=6 and i!=8 and i!=10 and i!=14 and i!=20 and i!=21 and i!=31 and i!=32 and i!=41 and i!=42 and i!=43:
			if at_publish_note(issue: i, simulator: false, first: b"", second: b"", edit dst: dst.as_mut_slice())!=0: return false
		if i!=0:
			if at_publish_next(phase: i, result: 3, bypass: false, local: false, handed: false)!=0: return false
		if i>21 and at_publish_next(phase: i, result: 1, bypass: false, local: false, handed: false)!=0: return false
		if i==5 or i==6 or i==7 or i==8 or i==9 or i>14:
			if at_publish_recipe(phase: i, store: false, bypass: true, ok: true, hit: false, unkeyable: false)!=0: return false
	return true
'''
