"""Observe the pin's callback order and admission expression with recorded providers."""
from pathlib import Path
import re
import subprocess

def stage(rust,work):
    src=rust/"engine/core-plan/src"
    field=(src/"field.rs").read_text()
    body=field[field.index("    let descriptions = descriptions.filter("):].split("\n}",1)[0]
    inspect=(src/"inspection.rs").read_text()
    edge=inspect[inspect.index("let edge_missing = SELECT & BOUND_STYLE"):].split(";",1)[0]+";"
    links=(src/"links.rs").read_text()
    constants="".join(re.search(rf"pub const {name}: u32 = .*?;",links)[0]+"\n"
                      for name in ("BOUND_STYLE","PROPERTY_WORDS"))
    probe=Path("oracle/dispatch.rs").read_text()
    # Exercise the same adapter functions as the package. Mutate before
    # and after each ABI call in this separate negative-control binary.
    adapter=Path("oracle/adapter/links.rs").read_text()
    loan=adapter[adapter.index("fn forest_request("):adapter.index("use exact_plan::Value as V;")]
    edge_fn=adapter[adapter.index("pub(crate) fn edge_missing("):]
    repeat=Path("oracle/adapter/repeated.rs").read_text()
    def inject(text,key,marker,early,replacement):
        assert text.count(marker)==1
        i=text.index(marker)
        return text[:i]+f'if fault("{key}_skip") {{ return {early}; }}\n'+text[i:].replace(marker,replacement,1)
    loan=inject(loan,"target","match k::cp_links_target(op, typed.is_some()).unwrap() {","Ok(None)",
        'let reply=k::cp_links_target(op, typed.is_some()).unwrap(); match if fault("target_replace") {1} else {reply} {')
    edge_fn=inject(edge_fn,"edge","match k::cp_links_edge(","false","let reply=k::cp_links_edge(")
    edge_fn=edge_fn.replace(').unwrap() {',').unwrap(); match if fault("edge_replace") {0} else {reply} {',1)
    repeat=inject(repeat,"repeated","phase = crate::cp_port::ffi::cp_links_repeated(","Ok(())",
        "phase = crate::cp_port::ffi::cp_links_repeated(")
    repeat=repeat.replace("let result = match phase", 'if crate::fault("repeated_replace") { phase=6; } let result = match phase')
    repeat=repeat.replace('if fault("repeated_skip")','if crate::fault("repeated_skip")')
    probe=probe.replace("// INSERT_ADAPTER",loan+"\n"+edge_fn+"\n"+repeat)
    (work/"dispatch.rs").write_text(constants+probe.replace("// INSERT_REPEATED",body).replace("// INSERT_EDGE",edge))

def harvest(c):
    stage(c.rust,c.work)
    c.run(2,"rustc","--edition=2024","-O","dispatch.rs","-Lnative=abi","-lstatic=links","-o","dispatch")
    traces,counts=c.run(2,"./dispatch",generator_seed="0xed6e").rsplit("edges\t",1)
    n,missing=map(int,counts.split())
    assert n>=1000000 and 0<missing<n
    c.rungs["2"][-1].update(edge_tables=n,missing=missing,repeated_traces=len(traces.splitlines()))
    for key in ("target","edge","repeated"):
        for op in ("skip","replace"):
            cmd=["./dispatch",key+"_"+op]
            result=subprocess.run(cmd,cwd=c.work,capture_output=True,text=True)
            refused=result.returncode!=0 and key+" mismatch" in result.stderr
            c.rungs["2"].append(dict(command=cmd,dispatch_fault=cmd[-1],
                                    exit=result.returncode,refused=refused))
            if not refused: raise RuntimeError(f"escaped {cmd}: {result.stderr[-400:]}")
    return traces
