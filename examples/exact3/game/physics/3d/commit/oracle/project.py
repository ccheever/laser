from pathlib import Path
faults={"receipt":"Ok(())","decide":"0","is_hot":"false","counts":"Ok(0)","diagnose":"Ok(())","removed_keys":"()"}
def install(src,skip=False):
    p=src/"commit.rs"
    code=p.read_text()
    bridge=Path(__file__).with_name("adapter").joinpath("bridge.rs").read_text()
    if skip:
        for name,ret in faults.items():
            at=bridge.index("{",bridge.index("fn "+name+"("))+1
            bridge=bridge[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+ret+';}'+bridge[at:]
    def replace(a,b,s):
        nonlocal code
        i=code.index(a)
        code=code[:i]+s+"\n    "+code[code.index(b,i):]
    replace("for r in &s.rows","{\n        let metas","receipt(s,&mut report,&mut work)?;")
    replace("sort_unique(remove);",'capacity(\n        "max_map_row_slots"',
            '''removed_keys(remove,&s.maps);
    let size=counts(w.resource::<ManifoldMetas3D>().0.len() as u64,remove.len() as u64,s.inserted,
        l.max_manifolds,"max_manifolds","manifolds")?;''')
    replace("if was && *present","for phase","let action=decide(was,*present,was && *present && ground.discontinuous(*p)); if action==2{")
    code=code.replace("was != *present","action==1")
    replace("let count = (touching_set","#[cfg(test)]",
        '''counts(touching_set.0.len() as u64,removed as u64,added as u64,l.max_touching_pairs,"max_touching_pairs","touching")?;
    drop(observed);
    drop(touching_set);''')
    replace("diagnostics.clamped_ccd =","let (config","diagnose(&mut diagnostics,s.ccd.clamped,s.degraded)?;")
    replace("let bits = |","let hot = |","")
    code=code.replace("(old.map(|p| bits(p.0)) != Some(bits(v)))","is_hot(old,v)")
    p.write_text(code+"\n"+bridge)
unit=["--lib","--","--include-ignored","--test-threads=1","publication_tests::","contact_owner_tests::","saved_row_tests::","sequence_tests::"]
saves=["--test","continuation","--test","earlier_rows","--test","durable_save","--test","save_layout","--","--include-ignored","--test-threads=1"]
suites=[("unit","3d",unit),("stock-unit","3d",unit),("saves","3d",saves),("stock-saves","3d",saves),("hulls","hulls",["--","--test-threads=1"])]
