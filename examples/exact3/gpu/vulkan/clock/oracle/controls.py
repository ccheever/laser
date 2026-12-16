"""Compile the actual adapter entries once and fault each independently."""
from pathlib import Path
import re
import group as g

def run(src=None):
    dest=g.S/"controls"
    dest.mkdir(exist_ok=True)
    # Enumerate from the *staged* adapter, after all substitutions.
    if src is None: src=g.S/"gpu/vulkan/src"
    names=set()
    for rel in ("pacing.rs","pacing/worker.rs","thread_join.rs","ffi/clock.rs","presentation_mode.rs","clock_inputs.rs"):
        names.update(re.findall(r"clock_bridge::(gv_\w+)",(src/rel).read_text()))
    ordinary=(src/"clock_bridge.rs").read_text()
    owner=(src/"clock_owner.rs").read_text()
    methods=set(re.findall(r'pub fn r#(\w+)\(',owner))
    def inject(m):
        name=m[1]
        if name not in names|methods: return m[0]
        start=m[0].index("{")+1
        result=m[0].rindex("Ok(")
        stop=m[0].rindex(")")
        return (m[0][:start]+f'\nif std::env::var("SKIP").as_deref()==Ok("{name}") {{return Ok(0)}}\n'
            +m[0][start:result]+f'if std::env::var("REPLACE").as_deref()==Ok("{name}") {{return Ok(u32::MAX)}}\n'
            +m[0][result:stop]+m[0][stop:])
    for file,code in (("clock_bridge",ordinary),("clock_owner",owner)):
        code=re.sub(r'(?ms)^    pub fn r#(\w+)\([^\n]+?\{.*?^    \}$' if file=="clock_owner" else r'(?ms)^pub fn (gv_\w+)\([^\n]+?\{.*?^\}$',inject,code)
        (dest/(file+".rs")).write_text(code)
    (dest/"clock_session.rs").write_bytes((src/"clock_session.rs").read_bytes())
    rust=(g.rust/"gpu/vulkan/src/pacing.rs").read_text()
    code=Path("oracle/clock.in").read_text().splitlines()[0]+"\n"+rust[rust.index("const SECOND"):rust.index("const POLL_INTERVAL")]
    code+="mod reference { use super::*;\n"+rust[rust.index("#[derive(Clone, Copy, Debug)]\npub struct DisplayUpdate"):rust.index("/// A Vulkan update does not bind")]
    code+=Path("oracle/owner-compare.in").read_text()+"}\n"+Path("oracle/controls.in").read_text()
    (dest/"main.rs").write_text(code)
    binary=dest/"checks"
    g.run(["rustc","--edition=2024","--cfg","test","-O","-Adead_code",dest/"main.rs","-L",f"native={g.S}","-lstatic=gvclock","-lstatic=extended","-o",binary],"compile-controls")
    count=int(g.run([binary],"controls"))
    result={"compared":count}
    for env in ["SKIP","REPLACE"]:
        caught=[]
        for name in sorted(names|methods):
            log=env.lower()+"-"+name
            g.run([binary],log,(101,),{env:name})
            assert "assertion" in (g.S/(log+".log")).read_text()
            caught.append(name)
        result[env]=caught
    return result
