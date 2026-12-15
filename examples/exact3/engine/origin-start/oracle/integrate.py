import os,shutil
from pathlib import Path

def install(tree,S):
    crate=tree/"engine/origin-start"
    os.environ["OST_LIB"]=str(S)
    for p in (crate/"src").glob("*.rs"): p.unlink()
    for p in Path("oracle/adapter").glob("*.rs"):
        shutil.copyfile(p,(crate if p.name=="build.rs" else crate/"src")/p.name)

def reset(tree):
    crate=tree/"engine/origin-start"
    for p in [crate/"build.rs",*(crate/"src").glob("*.rs")]:
        if p.is_file(): p.unlink()
    for p in (Path(os.environ["RUST_TREE"])/"engine/origin-start/src").glob("*.rs"):
        shutil.copyfile(p,crate/"src"/p.name)

def probes(tree,S,run):
    import re
    root=tree/"engine/origin-start/tests"
    dest=root/"observed"
    dest.mkdir(exist_ok=True)
    events=S/"events"
    if events.exists(): shutil.rmtree(events)
    events.mkdir()
    os.environ["OST_EVENTS"]=str(events)
    for p in (root/"start").glob("*.rs"):
        s=p.read_text().replace("exact_origin_start::start","crate::observe::start")
        if p.name=="main.rs": s+="\nmod observe;\n"
        s=s.replace("starting.pump()", "crate::observe::pump(starting.pump())")
        s=s.replace("closing.pump()", "crate::observe::close(closing.pump())")
        s=re.sub(r"((?:started|again)\.end\((?:BOUND|wait|Duration::from_secs\(20\))\))",r"crate::observe::end(\1)",s)
        if p.name=="support.rs":
            s=s.replace("Some(Worker::start_paged", 'crate::observe::record("paged"); Some(Worker::start_paged')
        if p.name=="calls.rs":
            s=s.replace("    (session, crate_)","    crate::observe::record(format!(\"calls {rows} {crate_:?}\"));\n    (session, crate_)")
        (dest/p.name).write_text(s)
    shutil.copyfile("oracle/observe.rs",dest/"observe.rs")
    p=root/"observed_flat.rs"
    p.write_text((root/"flat_link.rs").read_text().replace("exact_origin_start::start","crate::observe::start")+
                 '\n#[path="observed/observe.rs"] mod observe;\n')
    try:
        log=run(2,["cargo","test","--locked","--offline","-p","exact-origin-start","--test","observed","--test","observed_flat"],tree)
        cases=sorted(re.findall(r"^test (\S+) \.\.\. ok$",log,re.M))
        assert len(cases)>=41
        rows=[]
        for case in cases:
            path=events/case.replace("::","-")
            rows.append("case "+case)
            if path.exists(): rows.extend(path.read_text().splitlines())
        return "\n".join(rows)+"\n"
    finally:
        shutil.rmtree(dest)
        p.unlink()
