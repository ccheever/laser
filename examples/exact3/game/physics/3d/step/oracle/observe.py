"""Recover decisions from attempt using field values in place of World reads."""
from pathlib import Path

def observe(crate,adapter):
    raw=(crate/"src/step.rs").read_text()
    def part(a,b):
        i=raw.index(a)
        return raw[i:raw.index(b,i)]
    cases=Path(__file__).with_name("cases.rs").read_text()
    if adapter:
        actions=["charge(&l,finish,used,a,b)","stamp(&mut b,n)",
                 "wakes(&b.awake,epoch,&b.tested,sensor,&mut b.newly);",
                 "transport(old,u,t,n,t1,t2,seed,mu)",
                 "(idle(fresh,pending,frontier,movers,ground),batch_test(length,count),rediscover(local,tested,culled,extra),retry(ground,expanded,count,length))"]
    else:
        first=part("let admitted = l.scratch_bytes(ground.scratch()","    let soft =").replace("ground.scratch()","used").replace("b.tested.len() as u64","a").replace("scratch.bodies.len() as u64","b")
        last=part("let bytes = l.scratch_bytes(admitted, sweeps","    scratch.solve(")
        stamp=part("b.epoch = b.epoch.wrapping_add","    scratch\n        .gather_work").replace("d.slots.len().max(d.adjacent.len())","n")
        wake=part("for &p in &b.tested[first..]","        for &j in b.newly.iter()")
        wake=wake.replace("first..","..").replace(part("let sensor = |i|","\n"),"")
        warm=part("let impulse = check_vec3(old * v.jn","\n                    }")
        for a,b in [("v.jn[j]","seed[0]"),("v.jt1[j]","seed[1]"),("v.jt2[j]","seed[2]"),("p.n","n"),("r.j[i] =","let j ="),("r.t[i] =","let [x,y] ="),("r.j[i]","j")]:
            warm=warm.replace(a,b)
        idle=part("!fresh\n        && cold.pending","\n    {").replace("cold.pending == 0","!pending").replace("b.frontier.is_empty()","!frontier").replace("d.movers.is_empty()","!movers").replace("ground.pending()","ground")
        batch=part("b.frontier.len() > 32",";").replace("b.frontier.len()","length").replace("d.colliders","count")
        unseen=part("let unseen = match local","        if unseen").replace("b.tested.binary_search(&p).is_err()","!tested").replace("b.culled.binary_search(&p).is_ok()","culled")
        append=part("unseen && !b.extra.contains(&p)"," {").replace("b.extra.contains(&p)","extra")
        retry=part("ground.retry() || expanded"," {").replace("ground.retry()","ground").replace("b.extra.len() > n","length > count")
        flags=part("local == Some(true)",";")
        actions=["if finish{let (admitted,sweeps,rows)=(used,a,b);"+last+"Ok(bytes)}else{"+first+"Ok(admitted)}",
                 stamp+"stamped",part("let marked = |","\n")+wake,warm+"Ok([j,x,y])",
                 unseen+f"({idle},{batch},u32::from({flags})+2*u32::from({append}),{retry})"]
    for name,code in zip(("CHARGE","STAMP","WAKES","FRAME","FLAGS"),actions):
        cases=cases.replace("// "+name,code)
    return cases
