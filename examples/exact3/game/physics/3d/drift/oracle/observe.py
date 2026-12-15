"""Use the pinned flight loop's expressions, preserving operation order."""
from pathlib import Path

def observe(crate,adapter):
    raw=(crate/"src/ccd.rs").read_text()
    def part(a,b):
        i=raw.index(a)
        return raw[i:raw.index(b,i)]
    cases=Path(__file__).with_name("cases.rs").read_text()
    if adapter:
        strike="""let r=kd_strike(&mut sweep.4,vn,k,restitution,c,false)?;
        let (struck,impulse,slow)=(r.struck,r.impulse,r.slow);
        let push=kd_push(&x,&y,f,n,impulse,friction,slow)?;"""
        kick="kd_apply(body,f[end],push,end==0,flight[i].clamped);"
        plan="""let [a,z]=[0,1].map(|j|kd_endpoint(&b[j],flight[j],1-j,sweep.0));
        let r=kd_choose(&a,&z,refused,l.max_ccd_advances,prior);
        let q=kd_recheck(&a,&z,clock,dt,h,count,l.max_ccd_advances,matches!(hit,Event::Clamp(_)));
        (r.writable,r.skip,r.cap,r.limit,kd_earlier(r.writable,prior,dt,remaining),
         q.next,q.spent,q.revisit,q.plane,q.least)"""
    else:
        strike=part("let struck = paths::strikes","                    if let Some(pushed)")
        strike+=part("let slow = vn","                    let [i, j] = ids;")
        strike+=part("let normal = n * impulse;","                    for (end, i)").replace("let friction = proxies.map(|p| p.material.friction);","")
        kick="if !flight[i].clamped{"+part("let j = if end == 0 { -push }","                        if body.dynamic() {")+"}"
        plan=part("let writable = ids","                let found = search(")
        plan=plan.replace("if !writable","let skip= !writable").replace("self.uncertified[fresh..].contains(&sweep.0)","refused")
        plan=plan.replace("                {\n                    continue;\n                }",";")
        plan+=part("let next = (clock + dt).min(h);","                #[cfg(test)]\n                if spent")
        plan=plan.replace("if matches!(hit","let revisit=matches!(hit").rstrip().removesuffix("{")+";\n"
        plan+=part("if count == cap","                        let certified").replace("if count ==", "let plane=matches!(hit,Event::Clamp(_)) && count ==").replace("                    {\n",";\n")
        plan+="let earlier=!("+part("!writable && t >=", " {\n                    continue;").replace("t >=","dt >=")+") && "+part("first.as_ref().is_none_or("," {\n                    first = Some(").replace(" t <"," dt <")+";"
        plan+="(writable,skip,cap,limit,earlier,next,spent,revisit,plane,least)"
    return cases.replace("// STRIKE",strike).replace("// KICK",kick).replace("// PLAN",plan)
