from pathlib import Path
import hashlib, os, re, subprocess, sys, tempfile

here=Path(__file__).resolve().parent
api=here.parents[2]
sys.path.insert(0,str(api/"oracle"))
from workspace import mirror, method, suite, RUST
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"layout-jobs"

def configured(adapter):
    # The stock files stay untouched. Replay the closed fixture again in a
    # library probe so its private factory can pass its captures explicitly.
    src=(RUST/"layout/api/tests/frame_stack.rs").read_text()
    setup=src.split("use exact_layout::*;",1)[1].split("fn setup()",1)[0]
    case=src[src.index("#[test]\nfn cache_hits_require_"):src.index('#[path = "support/pair.rs"]')]
    if adapter:
        begin=case.index("    struct Probe {")
        end=case.index("    for kind in [",begin)
        case=case[:begin]+(here/"configured.rs").read_text()+case[end:]
        init=case[case.index("Probe {",case.index("    for kind in [")):case.index(") as Box<dyn SolverFrame>")]
        assert "kind: kind.clone()" in init and "stage: 0" in init and "child," in init
        case=case.replace(init,"Probe::capture(child, &kind)")
    return "\n#[cfg(test)] mod configured_jobs_audit { use crate::*;\n"+setup+case+"\n}\n"

def prepare():
    work=mirror("jobs_adapter")
    src=work/"layout/api/src"
    path=src/"retirement.rs"
    old=path.read_text()
    docs=old[old.index("    /// The owner"):old.index("    pub fn job(")]
    path.write_text((here/"retire.rs").read_text().replace("    pub fn job(",docs+"    pub fn job("))
    path=src/"job.rs"
    text=path.read_text().replace("budget.remaining.saturating_sub(1)","jobs_k::ffi::la_jobs_offer(budget.remaining).unwrap()")
    text=text.replace("budget.remaining += withheld;","budget.remaining=jobs_k::ffi::la_jobs_credit(budget.remaining,withheld).unwrap();")
    from scheduler import install
    text=install(text).replace("pub trait SolverFrame {","pub trait SolverFrame { fn jobs_provider(&self)->&'static str {core::any::type_name::<Self>()}")
    text+="\n"+(here/"providers.rs").read_text()
    import receipt
    text=receipt.install(src,text)
    text=text.replace("writes: VecDeque<Write<T>>","writes: JobWrites<T>").replace("writes: VecDeque::new()","writes: JobWrites::new(session,generation)")
    text=text.replace("use crate::no_std_collections::HashMap;","").replace("collections::{BTreeMap, LinkedList, VecDeque}","collections::LinkedList")
    text=text.replace("BTreeMap<ShapeTicket, (usize, ShapeInput)>","Vec<usize>")
    begin=text.index("if self.tree.mutations().is_none()",text.index("pub fn write("))
    end=text.index("self.writes.push_back(Box::new(edit));",begin)+len("self.writes.push_back(Box::new(edit));")
    text=text[:begin]+"""if !self.writes.enqueue(self.tree.mutations().is_some(),Box::new(edit)) {
            return WriteDisposition::ReadOnly;
        }"""+text[end:]
    text=text.replace("generation,\n            ..Default::default()", "generation,\n            inline_cache: InlineCacheSlot::owned(session,generation),\n            ..Default::default()")
    lines=src/"lines.rs"
    body=lines.read_text()
    begin=body.index("#[derive(Default)]\npub struct InlineCacheSlot")
    end=body.index("#[cfg(test)]",begin)
    lines.write_text(body[:begin]+(here/"cache_slot.rs").read_text()+body[end:])
    text=text.replace("stack: Vec<ActiveFrame>","stack: FrameStack")
    path.write_text(text+"\n"+(here/"writes.rs").read_text()+"\n"+(here/"stack.rs").read_text())
    import cold
    cold.views(src)
    path=src/"job/cold.rs"
    path.write_text(cold.install(path.read_text())+configured(True))
    import pages
    pages.install(src,api)
    import shape
    shape.install(src)
    for package in ("api","columns"):
        for ref in (RUST/f"layout/{package}/tests").rglob("*"):
            if ref.is_file():
                assert ref.read_bytes()==(work/ref.relative_to(RUST)).read_bytes()
    # Mark a call only after the generated wrapper checked the K result.
    # Keep the executable and real test name for isolated replay.
    source=(out/"jobs.rs").read_text()
    links=["-lstatic=jobs"]
    archives=[out/"libjobs.a"]
    for file in sorted((here.parents[1]/"owners").glob("*.lsrk")):
        name=file.stem
        folder=out/name
        source+="\npub mod "+name+" {\n"+(folder/(name+".rs")).read_text()+"\n}\n"
        links.extend([f"-Lnative={folder}",f"-lstatic={name}"])
        archives.append(folder/("lib"+name+".a"))
    from witness import instrument, entries
    source=instrument(source,entries(src))
    # Only fault runs set this selector. Each rerun must fail a named
    # behavioural assertion, not merely lose an export marker.
    def seed(name,where,mode,answer):
        nonlocal source
        start=source.index("pub fn "+name+"(")
        pos=source.index(where,start)
        assert pos < source.index("\n}",start)
        source=source[:pos]+f'    if std::env::var("LA_JOBS_SEED").as_deref()==Ok("{mode}") {{return Ok({answer})}}\n'+source[pos:]
    seed("la_jobs_compare","    let st =", "skip-compare","0")
    seed("la_jobs_compare","    Ok(out_ret)", "discard-compare","0")
    seed("la_jobs_poll_release","    let st =", "skip-release","25")
    seed("la_jobs_poll_release","    Ok(out_ret)", "discard-release","25")
    for which in ("begin","end"):
        name="la_jobs_"+which+"_call"
        answer="false" if which=="begin" else "0"
        seed(name,"    let st =", "skip-"+which,answer)
        seed(name,"    Ok(out_ret)", "discard-"+which,answer)
    for label,name,answer in [("view","la_jobs_overlay_view","false"),("mark","la_jobs_bookmark","false"),("inline","la_jobs_inline","0")]:
        seed(name,"    let st =", "skip-"+label,answer)
        seed(name,"    Ok(out_ret)", "discard-"+label,answer)
    seed("la_jobs_text_frame","    let st =", "skip-text","0")
    seed("la_jobs_text_frame","    Ok(out_ret)", "discard-text","0")
    for label,name in [("root","la_accepted_read"),("nested","la_jobs_nested"),("diff","la_jobs_diff")]:
        seed(name,"    let st =", "skip-"+label,"0")
        seed(name,"    Ok(out_ret)", "discard-"+label,"0")
    traced=out/"jobs_traced.rs"
    traced.write_text(source)
    digest=hashlib.sha256(b"".join(p.read_bytes() for p in archives)+traced.read_bytes()).hexdigest()
    lib=out/("libjobs_k-"+digest[:16]+".rlib")
    subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name=jobs_k","-O",
                    traced,f"-Lnative={out}",*links,"-o",lib],check=True)
    flags=f"-Ldependency={out} --extern=jobs_k={lib}"
    return work,dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)

def witnesses(hits,label):
    import json
    sites={p.name:sorted(set(p.read_text().splitlines())) for p in Path(hits).iterdir()}
    (out/(label+"-sites.json")).write_text(json.dumps(sites,indent=2))
    found={name:sorted({row.rsplit("\t",2)[0] for row in rows}) for name,rows in sites.items()}
    (out/(label+".json")).write_text(json.dumps(found,indent=2))
    return sorted(found)

def integrated():
    from retained import check_owners
    from font_check import check as check_font
    font=check_font("check")
    owners=check_owners(out,"check")
    work,env=prepare()
    reports=[]
    for package in ("exact-layout","exact-layout-columns"):
        with tempfile.TemporaryDirectory(dir=out) as hits:
            report=suite(work,package,"--","--include-ignored",env={**env,"LA_JOBS_HITS":hits})
            report["runtime_calls"]=witnesses(hits,package)
            assert {"la_jobs_open","la_jobs_enter","la_jobs_action","la_jobs_poll_release"}<=set(report["runtime_calls"])
            reports.append(report)
    reports.append(fixtures(work,env))
    reports[-1]['owners']=owners
    font_cases=int((out/"font_cases.txt").read_text())
    assert font_cases==1000000
    reports[-1]['font_abi']=dict(sweep=font,native=2,wasm=2,generated=font_cases)
    extra=probes(work,env)
    from challenges import verify
    from witness import entries
    faults=fault_checks(work,env)
    return reports, extra, faults, verify(work,out,entries(work/"layout/api/src"))

def fixtures(work,env):
    with tempfile.TemporaryDirectory(dir=out) as hits:
        report=suite(work,"exact-layout","--test","jobs","--test","frame_stack","--","--test-threads=1",
            env={**env,"LA_JOBS_HITS":hits,"LA_JOBS_FIXTURES":"1"},label="providers")
        report["runtime_calls"]=witnesses(hits,"fixtures")
        report["providers"]="K fixture solvers"
        assert report["passed"]==19 and {"la_jobs_text_frame","la_jobs_nested","la_jobs_diff","la_jobs_end_call"}<=set(report["runtime_calls"])
        return report

def fault_checks(work,env):
    from workspace import OUT
    checks=[]
    for label,name,test,reason in [
        ("root","la_accepted_read","accepted_root_moves","accepted root missing"),
        ("nested","la_jobs_nested","nested_questions_propagate_estimates_and_replay_the_final_child_proof","invalid nested continuation"),
        ("diff","la_jobs_diff","nested_questions_propagate_estimates_and_replay_the_final_child_proof","missing receipt hold"),
        ("text","la_jobs_text_frame","failure_delivers_provisional_geometry_and_retries_the_next_layout","invalid text continuation"),
        ("view","la_jobs_overlay_view","cold_attempt_and_bookmark","ordered overlay required"),
        ("mark","la_jobs_bookmark","cold_attempt_and_bookmark","matched bookmark required"),
        ("inline","la_jobs_inline","cold_attempt_and_bookmark","invalid inline reply"),
        ("begin","la_jobs_begin_call","frame_loan","frame loan rejected"),
        ("end","la_jobs_end_call","frame_loan","invalid frame reply"),
        ("compare","la_jobs_compare","reuse_equal_allocations","equal allocation must reuse the checked shape"),
        ("release","la_jobs_poll_release","release_requires_credit","waiting release requires credit")]:
        for kind in ("skip","discard"):
            seed=kind+"-"+label
            cmd=["cargo","test","--offline","--locked","--release","-p","exact-layout","--lib","jobs_audit::"+test,"--","--test-threads=1"]
            if label in ("nested","diff"): cmd[7:9]=["--test","frame_stack",test]
            if label=="text": cmd[7:9]=["--test","jobs",test]
            with tempfile.TemporaryDirectory(dir=out) as hits:
                run=subprocess.run(cmd,cwd=work,env={**os.environ,**env,"LA_JOBS_HITS":hits,
                     "LA_JOBS_SEED":seed,"LA_JOBS_FIXTURES":"1","CARGO_TARGET_DIR":str(OUT/("target-"+work.name))},
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                (out/(seed+".log")).write_text(run.stdout)
                called=(Path(hits)/name).exists()
                assert run.returncode==101 and reason in run.stdout and "1 failed" in run.stdout, (seed,run.stdout[-1500:])
                assert called==(kind=="discard"), (seed,called)
                checks.append(dict(seed=seed,command=" ".join(cmd),called=called,refused=True,assertion=reason))
    print("Integrated faults refused",len(checks))
    return checks

def probes(work,env):
    results=[]
    for role,target,flags in [("control",mirror("jobs_control"),{}),("adapter",work,env)]:
        path=target/"layout/api/src/job/cold.rs"
        with path.open("a") as f:
            source=(here/"probes.rs").read_text()
            if role=="control": source+=configured(False)
            if role=="adapter":
                source=source.replace("sink.records.drain(..)", "sink.records.drain(..).map(cold_observation)")
                source=source.replace("sink.bookmarks.drain(..)", "sink.bookmarks.drain(..).map(|[n,f,s]| (cold_node(n),FragmentId(f as u32),s))")
                source=source.replace("*counts.get_or_insert_with(n, || 0) += 1;", "counts.add(n);")
                source=source.replace("// CHECK_RELEASE_SIZE","assert_eq!(owner.jobs_storage(),(2,6));")
                source=source.replace("// CHECK_TICKET_SIZE","""let t=j.state.shaping.as_ref().unwrap().tables();
                assert_eq!((t.directory[0],t.directory[2],t.pending.len()),(8,0,15));""")
            f.write("\n"+source)
        with tempfile.TemporaryDirectory(dir=out) as hits:
            result=suite(target,"exact-layout","--lib","jobs_audit::","--","--test-threads=1",
                         env={**flags,"LA_JOBS_HITS":hits},label="audit")
            assert result["passed"]>0 and result["ignored"]==0
            if results: assert result["passed"]==results[0]["passed"]
            result["role"]=role
            result["runtime_calls"]=witnesses(hits,role)
            results.append(result)
    return results

if __name__=="__main__": print(integrated())
