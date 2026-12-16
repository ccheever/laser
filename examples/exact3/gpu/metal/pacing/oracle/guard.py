"""Check that each overlay consumes the result, including on correct-answer bypass.

Use the same Rust probes and extracted bodies twice. The first executable
perturbs a single K return after the real call. For each control, restore
the original Rust method in the second executable when selected. A control
must match stock under that perturbation, and therefore fail the liveness
check. Neither perturbations nor control switches enter the Cargo overlay.
"""
import os
from pathlib import Path
import re
import shutil
import sys

import spec

# Binding name -> Rust methods replaced by that entry. Each key is
# checked against the list of calls in both production files.
methods = {
    "gm_pacing_exchange":[],
    "gm_pacing_rate":["frame_rate"],
    "gm_pacing_quarantine":["pace_metal_layer_inner"],
    "gm_pacing_access":["pacer(&self, surface:", "pacing_probe"],
    "gm_pacing_handoff":["next_display_update"],
    "gm_pacing_latency":["validate_latency"],
    "gm_pacing_matches":["matches"],
    "gm_link_slot_profile":["begin_update","deliver","fault","put_back","pause","resume","retire",
                    "detached(&self","start","stop","orphan"],
    "gm_link_take":["next"],
    "gm_link_retire":["detached(&mut self"],
    "gm_pacing_wait":["wait_slice"],
    "gm_pacing_start":["pace_metal_layer_inner"],
    "gm_pacing_state":["pacing"],
    "gm_pacing_capacity":["record_presentations"],
    "gm_pacing_alive":["alive"],
    "gm_link_post":[],
    "gm_link_plan":[],
    "gm_link_step":["pacing_thread"],
    "gm_link_done":["pacing_thread"],
    "gm_pacing_control":["pause","resume","retarget","set_latency","stop"],
}
calls = re.compile(r"\b(?:gm_pacing(?:_owner|_jobs|_device|_store)?|owner)::(gm_\w+)\(")

def body(text,method):
    anchor="fn "+method+("" if "(" in method else "(")
    assert text.count(anchor)==1,anchor
    start=text.index("{",text.index(anchor))
    depth=0
    for i in range(start,len(text)):
        depth+=(text[i]=="{")-(text[i]=="}")
        if depth==0: return start,i+1
    raise ValueError(method)

def perturb(text):
    for m in reversed(list(calls.finditer(text))):
        name=m[1]
        depth=1
        end=m.end()
        while depth:
            depth+=(text[end]=="(")-(text[end]==")")
            end+=1
        # Keep the real call. Change only the returned word or output.
        value={"gm_link_post":"{row.kind=7; v}","gm_link_plan":"{row.paused^=1; v}",
               "gm_pacing_rate":"{fields[2]^=1; v}",
               "gm_pacing_quarantine":"!v","gm_pacing_matches":"!v","gm_pacing_latency":"!v",
               "gm_pacing_control":"1","gm_link_done":"4","gm_link_take":"5"}.get(name,"v^1")
        text=text[:end]+f'.map(|v| if crate::fault("{name}") {{ {value} }} else {{v}})'+text[end:]
    return text

def control(text,stock,thread):
    for name,labels in methods.items():
        if thread!=(name in ["gm_link_step","gm_link_done","gm_pacing_control"]):continue
        for label in labels:
            a,b=body(stock,label)
            i,j=body(text,label)
            pre="let jobs=Decoded(jobs);" if label=="pacing_thread" else ""
            text=text[:i+1]+f'if crate::skip("{name}") {{ '+pre+'return '+stock[a:b]+'; }'+text[i+1:]
    if thread:
        text+=Path("oracle/mail-control.rs").read_text()
        text=text.replace("let mut row = gm_pacing_jobs::GmLinkJob::default();",
                          'if crate::skip("gm_link_post") {return original_job(kind,value,reply);} let mut row = gm_pacing_jobs::GmLinkJob::default();')
        text=text.replace("let mut row = Scheduled::default();",
                          'if crate::skip("gm_link_plan") {return original_plan(config);} let mut row = Scheduled::default();')
    return text

def audit(work,root,run,expected):
    target=work/"audit"
    target.mkdir(exist_ok=True)
    tree=target/"gpu"
    src=tree/"metal/src"
    (src/"ffi").mkdir(parents=True,exist_ok=True)
    files=["pacing.rs","ffi/link.rs"]
    for f in files+["pacing_tests.rs"]:
        shutil.copyfile(root/"src"/f,src/f)
    own=Path.cwd()
    sys.path.insert(0,str(own.parent/"oracle"))
    import overlay
    try:
        os.chdir(own.parent)
        overlay.overlay(tree)
    finally:
        os.chdir(own)
    names=set(calls.findall("\n".join((src/f).read_text() for f in files)))
    assert names==methods.keys(),names^methods.keys()
    for p in Path("oracle").glob("*.rs"):
        shutil.copyfile(p,target/p.name)
    with (target/"reference.rs").open("a") as f:
        f.write("""
fn fault(n:&str)->bool {std::env::var("GM_FAULT").as_deref()==Ok(n)}
fn skip(n:&str)->bool {std::env::var("GM_SKIP").as_deref()==Ok(n)}
""")
    env=dict(os.environ,GM_WORK=str(work),GM_SKIP="",GM_FAULT="")
    for variant in ("live","control","stock-cell"):
        bypass=variant!="live"
        for name,extract in [("original.rs",spec.source),("thread.rs",spec.thread)]:
            source=extract(tree/"metal")
            if name=="original.rs":
                if variant=="stock-cell":
                    # Remove K storage entirely for this build. The unmodified
                    # methods now read and replace the original Option<Pending>.
                    source=source.replace(Path("oracle/adapter/cell.rs").read_text(),
                                          Path("oracle/guard-cell.rs").read_text())
                    source=source.replace("pub pending: PendingLoan,", "pub pending: Option<Pending>,")
                else:
                    source+=Path("oracle/cell-fixture.rs").read_text()
            code=perturb(source)
            if variant=="control":
                stock=extract(root).replace("slot.pending = Some(pending);","slot.pending = Some(pending).into();")
                code=control(code,stock,name=="thread.rs")
            (target/name).write_text(code)
        exe=target/variant
        run(["rustc","--edition=2024",*spec.flags,target/"reference.rs","-L",work,
             "-lstatic=candidate","-o",exe],exe.name+"-build.log",env=env)
        assert run([exe],exe.name+"-baseline.log",env=env)==expected
        if variant=="live":
            assert spec.limits(work,run,variant,env)==Path("oracle/limits").read_text()
        for name in sorted(names):
            if bypass and (variant=="stock-cell")!=(name=="gm_pacing_exchange"): continue
            args=dict(env,GM_FAULT=name,GM_SKIP=name if bypass else "")
            output=run([exe],exe.name+"-"+name+".log",env=args,probe=True,timeout=30)
            assert (output==expected)==bypass,(name,bypass)
    return sorted(names)
