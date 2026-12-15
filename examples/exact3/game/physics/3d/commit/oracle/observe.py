"""Extract finalize's operations before any World write."""
from pathlib import Path

def observe(crate,adapter):
    src=(crate/"src/commit.rs").read_text()
    def part(start,end):
        i=src.index(start)
        return src[i:src.index(end,i)]
    cases=Path(__file__).with_name("cases.rs").read_text()
    if adapter:
        actions=["receipt(&mut s,&mut report,&mut work)?;",
                 "removed_keys(remove,&s.maps);",
                 'counts(base,removed,added,limit,"max_manifolds","manifolds")',
                 "diagnose(&mut diagnostics,s.ccd.clamped,s.degraded)?;",
                 "is_hot(old,v)",
                 "decide(was,present,discontinuous)"]
    else:
        size=part("let size = (w.resource","    capacity(\n        \"max_map_row_slots\"")
        size=size.replace("(w.resource::<ManifoldMetas3D>().0.len() as u64)","base").replace("remove.len() as u64","removed").replace("s.inserted","added").replace("l.max_manifolds","limit")
        gate=part("if was && *present"," {\n            for phase").replace("ground.discontinuous(*p)","discontinuous")
        actions=[part("for r in &s.rows","    {\n        let metas"),
                 part("sort_unique(remove);","    let size = (w.resource"),
                 size+"Ok(size)",part("diagnostics.clamped_ccd =","    let (config"),
                 part("let bits = |","    let hot")+part("(old.map(|p| bits",".then_some"),
                 "let present=&present; "+gate+"{2}else{u32::from("+part("was != *present","\n")+")}"]
    for name,code in zip(("ROW","REMOVE","SIZE","DIAG","HOT","OBSERVE"),actions):
        cases=cases.replace("// "+name,code)
    return cases
