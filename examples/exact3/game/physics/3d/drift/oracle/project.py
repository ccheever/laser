from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
projections=("search","terrain","broad","bodies","geometry","mesh","convex")
faults={"kd_strike":'Err(StepError::Invalid("nonfinite scalar"))',"kd_push":"Ok(V::ZERO)","kd_apply":"()",
        "kd_choose":"Default::default()","kd_earlier":"false","kd_recheck":"Default::default()"}
def install(src,skip=False):
    spec=spec_from_file_location("search_provider","search/oracle/project.py")
    provider=module_from_spec(spec)
    spec.loader.exec_module(provider)
    provider.install(src)
    p=src/"ccd.rs"
    s=p.read_text()
    bridge=Path(__file__).with_name("adapter").joinpath("bridge.rs").read_text()
    if skip:
        for name,ret in faults.items():
            at=bridge.index("{",bridge.index("fn "+name+"("))+1
            bridge=bridge[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+ret+';}'+bridge[at:]
    def replace(left,right,new):
        nonlocal s
        a=s.index(left)
        b=s.index(right,a)
        s=s[:a]+new+s[b:]
    replace("                let writable = ids","                let found = search(", """
                let [ax,bx]=[0,1].map(|j|kd_endpoint(&b[ids[j]],flight[ids[j]],ids[1-j],sweep.0));
                let prior=first.as_ref().map(|&(best,..)|best);
                let policy=kd_choose(&ax,&bx,self.uncertified[fresh..].contains(&sweep.0),l.max_ccd_advances,prior);
                if policy.skip{continue;}
                let (cap,limit)=(policy.cap,policy.limit);
""")
    replace("                    let start = flight","                        let certified =", """
                    let check=kd_recheck(&ax,&bx,clock,t,h,count,l.max_ccd_advances,true);
                    if check.plane{
                        let least=check.least;
""")
    replace("                if !writable && t", "                    first = Some(", """
                if kd_earlier(policy.writable,prior,t,remaining){
""")
    replace("            let next = (clock + dt)", "                #[cfg(test)]\n                if spent", """
            let [ax,bx]=[0,1].map(|j|kd_endpoint(&b[ids[j]],flight[ids[j]],ids[1-j],key));
            let check=kd_recheck(&ax,&bx,clock,dt,h,count,l.max_ccd_advances,matches!(hit,Event::Clamp(_)));
            let (next,spent)=(check.next,check.spent);
            if check.revisit{
""")
    replace("                    let struck = paths::strikes", "                    let [i, j] = ids;", """
                    #[cfg(test)]
                    let force=self.fault==crate::support_tests::SupportFault::EveryResponse;
                    #[cfg(not(test))]
                    let force=false;
                    let response=kd_strike(&mut sweep.4,vn,k,restitution,c,force)?;
                    let (struck,impulse,slow)=(response.struck,response.impulse,response.slow);
                    if let Some(pushed)=self.pushed.as_mut().filter(|_|response.pushed){pushed.push(key);}
""")
    replace("                    let normal = n * impulse;", "                        if body.dynamic() {", """
                    let push=kd_push(&x,&y,f,n,impulse,proxies.map(|p|p.material.friction),slow)?;
                    for (end,i) in ids.into_iter().enumerate(){
                        let body=&mut b[i];
                        kd_apply(body,f[end],push,end==0,flight[i].clamped);
                        if flight[i].clamped{continue;}
""")
    p.write_text(s+"\n"+bridge)
suites=[
    ("spin","3d",["--lib","--","--include-ignored","--test-threads=1","clamp_spin::","spin_tests::"]),
    ("sweeps","3d",["--test","sweep","--test","free_and_swept","--","--include-ignored","--test-threads=1"]),
    ("stock-sweeps","3d",["--test","sweep","--test","free_and_swept","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
