import re,os,shutil,sys
from pathlib import Path

def stamp():
    folder=Path("vendor/stamp")
    chunks=[]
    for name,decl in [("types","record AstWriter"),("lib","fn ast_eq"),("plist","fn ast_put")]:
        text=(folder/(name+".lsrk")).read_text()
        chunks.append(re.search("^"+decl+r"\b[^\n]*(?:\n\t[^\n]*)*",text,re.M)[0])
    return "\n".join(chunks)+"\n"+(folder/"fs_confined.lsrk").read_text()

def install(work,tree,root):
    os.environ["AH_WORK"]=str(work)
    shutil.copyfile("oracle/adapter/value.rs",work/"value.rs")
    tool=tree/"apple/tool"
    shutil.copyfile("oracle/adapter/build.rs",tool/"build.rs")
    adapter=Path("vendor/stamp/fs_confined.rs").read_text()
    adapter=adapter.replace("use crate::{ast, StampError};","use super::k as ast; use exact_apple_stamp::StampError;")
    (work/"confined.rs").write_text(adapter)
    for name in ("haptics","ahap"):
        rel=Path("apple/tool/src/build")/(name+".rs")
        orig=(root/rel).read_text()
        tests=orig[orig.index("#[cfg(test)]"):]
        (tree/rel).write_text(Path("oracle/adapter",name+".rs").read_text()+"\n"+tests)
        assert (tree/rel).read_text().endswith(tests)

def record(log,row):
    summaries=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",log)
    if summaries:
        if "--no-fail-fast" not in row["command"]: summaries=summaries[-1:]
        row.update(zip(("passed","failed","ignored","filtered"),[sum(map(int,col)) for col in zip(*summaries)]))
        row["suites"]=len(summaries)
    if row["exit"] or not summaries:
        row["failures"]=[x for x in log.splitlines() if x.endswith(" ... FAILED")]
        row["output"]=log[-1500:].replace(os.environ["AH_WORK"],"$WORK")
    print(row["command"],row.get("passed"),"passed",row.get("failed"),"failed",flush=True)
    return summaries and not row["exit"] and row["passed"]>0

def suites(work,tree,root,run):
    install(work,tree,root)
    old=os.environ.copy()
    try:
        os.environ.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
        os.environ.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
        home=work/"home"
        home.mkdir(exist_ok=True)
        os.environ.update(HOME=str(home),CARGO_NET_OFFLINE="true",CLANG_MODULE_CACHE_PATH=str(work/"clang"),
                          SWIFT_MODULECACHE_PATH=str(work/"swift"),TMPDIR=str(work.parent.parent))
        cmd=["cargo","test","--offline","--locked","-p"]
        tests=[("scoped",["exact-apple-tool","--lib","--","build::ahap::","build::haptics::"]),
               ("dependent",["exact-macos","--lib","--"]),
               # Match the lead checker. The unrelated signal test calls kill(1, SIGTERM).
               ("library",["exact-apple-tool","--lib","--","--skip",
                           "terminating_an_exited_process_is_done_and_a_refused_signal_is_not"])]
        if sys.platform=="darwin":
            tests.insert(2,("dependent_all",["exact-macos","--no-fail-fast","--"]))
            tests.insert(1,("playback",["exact-apple-tool","--test","haptic_playback","--"]))
        passed=True
        for name,flags in tests:
            log,row=run(cmd+flags+["--test-threads=1"],name,tree,None)
            passed=bool(record(log,row)) and passed
        if sys.platform=="darwin":
            original=(root/"apple/tool/tests/haptic_playback.rs").read_text()
            (work/"probe.rs").write_text(original.split("fn run_probe(")[0]+Path("oracle/probe.rs").read_text())
            run(["rustc","--test","--edition=2021","probe.rs","-L","native=.","-l","static=haptic","-o","probes"],"probe_build")
            log,row=run([work/"probes","--test-threads=1"],"probes",tree/"apple",None)
            passed=bool(record(log,row)) and passed
        return passed
    finally:
        os.environ.clear()
        os.environ.update(old)

def stock(tree,root,run):
    for name in ("haptics","ahap"):
        rel=Path("apple/tool/src/build")/(name+".rs")
        shutil.copyfile(root/rel,tree/rel)
    name="ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result"
    cmd=["cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","--","--exact",name,"--test-threads=1"]
    log,row=run(cmd,"stock",tree,None)
    record(log,row)
    row["reference"]=True
    if row["exit"] and "Swift has " not in log:
        raise RuntimeError(row)

def bypass(work,tree,root,run):
    import json
    cases={
        "validate":("Ok(Validation::default())","ahap","ahap_overlapping_events_and_automation"),
        "read":("Ok(Self::default())","haptics","seeded_haptics_reject_unbound_cues_and_unsafe_or_missing_resources"),
        "for_plan":("Ok(Self::default())","haptics","seeded_haptic_admission_requires_a_cue_source_and_valid_resource"),
        "stage":("Ok(())","haptics","stage_only_declared_patterns_and_their_bundle_relative_audio"),
        "action_prefix":('"exact_session_"',"haptics","seeded_haptic_links_follow_actions_gestures_and_patterns"),
        "link":("()","haptics","seeded_haptic_links_follow_actions_gestures_and_patterns"),
        "link_press":("false","haptics","press_feedback_sources_follow_the_controls_that_can_play_them"),
    }
    calls={"validate":"at_ahap_validate","read":"at_haptics_for_value","for_plan":"at_haptics_admit",
           "stage":"at_haptics_stage","action_prefix":"at_haptics_prefix",
           "link":"at_haptics_link","link_press":"at_haptics_press"}
    try:
        # Observe the generated binding after the actual foreign call succeeds.
        # Also change a successful return after the call. A caller discarding
        # it in favor of the original Rust answer would pass that negative test.
        faults={
            "at_ahap_validate":"if out_ret>0 && dst[0]<2 {dst[0]^=1;}",
            "at_haptics_for_value":"dst[..2].fill(0); out_ret=2;",
            "at_haptics_admit":"out_ret=0;",
            "at_haptics_stage":"job[0]=0; out_ret=0;",
            "at_haptics_prefix":"out_ret=0;",
            "at_haptics_link":"dst[..2].fill(0); out_ret=2;",
            "at_haptics_press":"dst[0]=0; out_ret=1;",
            "at_haptics_cue":"if out_ret>0 {out_ret-=1;}",
        }
        bindings=(work/"abi/haptic.rs").read_text()
        for entry in [*calls.values(),"at_haptics_cue"]:
            pos=bindings.index("LaserError::from_status(st)?;",bindings.index("let st = unsafe { laser_"+entry+"("))
            pos=bindings.index("\n",pos)
            probe=f'\n    eprintln!("K_RETURN {entry}");'
            probe+=f'\n    if std::env::var("AH_ALTER").as_deref()==Ok("{entry}") {{ {faults[entry]} eprintln!("K_ALTER {entry}"); }}'
            bindings=bindings[:pos]+probe+bindings[pos:]
        (work/"observed.rs").write_text(bindings)
        hp=tree/"apple/tool/src/build/haptics.rs"
        hp.write_text(hp.read_text().replace("/abi/haptic.rs","/observed.rs"))
        for name,(value,module,_) in cases.items():
            path=tree/f"apple/tool/src/build/{module}.rs"
            src=path.read_text()
            pos=src.index("{",src.index(f"fn {name}("))+1
            path.write_text(src[:pos]+f'\nif std::env::var("AH_SKIP").as_deref()==Ok("{name}") {{return {value};}}\n'+src[pos:])
        cmd=["cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","--no-run","--message-format=json"]
        log,_=run(cmd,"bypass_build",tree)
        exe,=[r["executable"] for r in (json.loads(line) for line in log.splitlines() if line.startswith("{"))
              if r.get("executable") and r["target"]["name"]=="exact_apple_tool"]
        for name,(_,module,test) in cases.items():
            target=f"build::{module}::tests::{test}"
            os.environ.pop("AH_SKIP",None)
            observed,live=run([exe,"--exact",target,"--nocapture"],"observe_"+name,tree/"apple/tool")
            seen=re.findall(r"K_RETURN (at_\w+)",observed)
            assert "1 passed; 0 failed" in observed and calls[name] in seen,(name,seen)
            if name=="stage": assert "at_haptics_cue" in seen
            live.update(observed=sorted(set(seen)),passed=1)
            for entry in [calls[name]]+(["at_haptics_cue"] if name=="stage" else []):
                os.environ["AH_ALTER"]=entry
                log,row=run([exe,"--exact",target,"--nocapture"],"alter_"+entry,tree/"apple/tool",False)
                os.environ.pop("AH_ALTER")
                assert "K_ALTER "+entry in log and target+" ... FAILED" in log and "0 passed; 1 failed" in log,log[-1200:]
                row["altered_return"]=entry
            os.environ["AH_SKIP"]=name
            log,row=run([exe,"--exact",target],"skip_"+name,tree/"apple/tool",False)
            row["skipped_entry"]=name
            assert target+" ... FAILED" in log and "0 passed; 1 failed" in log,log[-1500:]
        print("Adapter skips refused",len(cases),"changed returns refused",len(faults),flush=True)
    finally:
        os.environ.pop("AH_SKIP",None)
        os.environ.pop("AH_ALTER",None)
        install(work,tree,root)
