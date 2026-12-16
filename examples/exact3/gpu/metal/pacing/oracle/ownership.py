"""Compare both real overlays, then substitute each stock Rust method in turn."""
from pathlib import Path
import os
import re
import shutil


def method(src, signature):
    start=src.index("fn "+signature)
    pos=src.index("{",start)
    depth=0
    for j in range(pos,len(src)):
        depth+=(src[j]=="{")-(src[j]=="}")
        if not depth: return src[start:pos],src[pos:j+1]
    raise ValueError(signature)


def check(work,laser,run):
    import spec
    import overlay
    tree=work/"trial"
    root=tree/"metal"
    (root/"src/ffi").mkdir(parents=True,exist_ok=True)
    for rel in ("src/pacing.rs","src/ffi/link.rs","src/pacing_tests.rs"):
        shutil.copyfile(Path(os.environ["RUST_TREE"],"gpu/metal",rel),root/rel)
    overlay.overlay(tree)
    original=(work/"original.rs").read_text()
    mixed=spec.source(root).replace('env!("GM_WORK")', '"."')
    mixed=mixed.replace('concat!(".", "/abi/', 'concat!("abi/')
    fixture=(work/"reference.rs").read_text()
    def build(adapter,lib,name,fail=False):
        (work/"overlay.rs").write_text(adapter)
        f=fixture.replace('include!("original.rs")','include!("overlay.rs")')
        if lib=="challenge":
            f=f.replace("    pub fn run() {",Path("oracle/challenge.rs").read_text()+"\n    pub fn run() {")
            f=f.replace("oracle::run()","oracle::challenge()")
        (work/"probe.rs").write_text(f)
        run(["rustc","--edition=2024","-Awarnings",*spec.flags,work/"probe.rs",
             "-L",work,"-lstatic="+lib,"-o",work/"probe"],"compile-"+name+".log")
        return run([work/"probe"],"probe-"+name+".log",negative=fail)

    # Run every observation through the actual Rust-to-K adapter too.
    assert build(mixed,"candidate","mixed")== (work/"observed").read_text()
    edits={
        "gm_pacing":[("bits>=0x3f800000","bits>0x3f800000"),("range[2]=rate","range[2]=0"),
                     ("if op==3: s[3]=1","if op==3: s[3]=0")],
        "gm_visitors":[("slot.begun=slot.begun+1","slot.begun=slot.begun+2"),
                       ("if op==2 or op==3:","if op==3:"),("if not ok:","if true:")],
        "gm_detach":[("if metal: return 1","if metal: return 2"),("return 3\n\n// Defer","return 0\n\n// Defer"),
                     ("if ok: return 1","if true: return 1"),("if fault: return 1","if fault: return 0"),
                     ("if reported: return 4","if reported: return 0")],
    }
    for stem in ["rows","link",*edits]:
        src=(work/(stem+".lsrk")).read_text()
        for old,new in edits.get(stem,[]):
            assert src.count(old)==1, old
            src=src.replace(old,new)
        (tree/(stem+".lsrk")).write_text(src)
    run([laser,"build",tree/"link.lsrk","--release","--lean","--static-lib",work/"libchallenge.a"],"challenge.log")
    build(mixed,"challenge","altered")
    # Invoke the challenged production method on a fresh receiver first.
    # Returning the original method on the real receiver must fail its own assertion.
    calls={
        "gm_pacing_latency":("validate_latency(","changed(latency)"),
        "gm_pacing_rate":("frame_rate(","changed(rate)"),
        "gm_pacing_step":("pause(","Shared::default().changed()"),
        "gm_link_begin":("begin_update(","Shared::default().changed()"),
        "gm_link_deliver":("deliver(","Shared::default().changed(None,update,generation)"),
        "gm_link_detached":("detached(&self, result:","{let s=Shared::default();s.slot().orphan=Some(());s.changed(result.clone(),|_|{})}"),
        "gm_pacing_source":("choose_source(","changed(available,ca_available)"),
        "gm_pacing_status":("pacing(","self.changed()"),
        "gm_pacing_claim":("orphan(","pacer(2).changed(())"),
        "gm_pacing_take":("next(","{let p=pacer(0);p.shared.slot().fault=Some(String::new());p.changed(Duration::ZERO)}"),
        "gm_pacing_join":("detached(&mut self)","pacer(1).changed()"),
    }
    entries=re.findall(r"gm_\w+::(gm_\w+)\(",mixed)
    assert set(entries)==set(calls) and len(entries)==len(calls),entries
    for entry in entries:
        sig,call=calls[entry]
        header,body=method(mixed,sig)
        stock=method(original,sig)[1]
        hidden=header.replace("fn "+sig.split("(")[0]+"(","fn changed(")
        replaced=hidden+body+"\n"+header+"{let _="+call+";"+stock+"}"
        output=build(mixed.replace(header+body,replaced),"challenge",entry,True)
        assert "stock result: "+entry in output,output
    return dict(entries=len(entries),refused=entries)
