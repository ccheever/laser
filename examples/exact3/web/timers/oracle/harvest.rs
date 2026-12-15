use crate::{admission::clock, plan::Plan, timer_inputs as inputs, wall_time};
use exact_plan::{Opcode, Stdlib};
use std::fmt::Write;

fn save(out: &mut String, name: &str, kind: u32, words: &[u32], text: &str, result: Result<String,String>) {
    let hex=|s:&str| s.bytes().map(|b|format!("{b:02x}")).collect::<String>();
    let status=if result.is_err(){5}else{0};
    let args=words.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    writeln!(out,"{name}\t{kind}\t{args}\t{}\t{status}\t{}",hex(text),hex(&result.unwrap_or_else(|e|e))).unwrap();
}

fn reads(ops:&[u32])->bool {
    ops.chunks_exact(2).any(|a|a==[Opcode::Call as u32,Stdlib::PerformanceNow as u32])
}

fn plan_vectors(out:&mut String, p:&Plan, full:bool) {
    let all=inputs::all(p);
    let reached=inputs::reached(p);
    let action=clock::action_clock(p);
    let epoch=wall_time::reads(p).contains("epochAtZero");
    let n=all.len() as u32;
    save(out,"action",n,&[all,reached].concat(),"",Ok((action as u8).to_string()));
    let policies=inputs::policies(p);
    save(out,"enabled",policies.len() as u32/3,&[],"",Ok((clock::enabled(p) as u8).to_string()));
    for snapshot in [false,true] {
        save(out,"requirement",snapshot as u32,&policies,"",Ok(clock::requirement(p,snapshot).unwrap_or("").into()));
    }
    let flags:Vec<_>=p.timers.iter().map(|t|reads(&inputs::timer(p,t)) as u32).collect();
    for count in 0..=flags.len() {
        let ids:Vec<_>=(0..count).collect();
        let mut data=flags.clone();
        data.extend(ids.iter().map(|&id|id as u32));
        save(out,"cold",flags.len() as u32,&data,"",Ok(clock::cold_origin(p,&ids)));
    }
    let hooks=["/*clock.sample*/()=>performance.now()","/*clock.prepare*/","/*clock.release*/","/*clock.retire*/"];
    let runtime=format!("/*clock.entry*/🌙{}!",hooks.join("-"));
    let mut cases=vec![(runtime.clone(),true,false)];
    if full {
        cases.push((runtime.replace(hooks[0],""),false,true));
        cases.push((runtime.clone(),false,false));
        for hook in hooks.into_iter().chain(["/*clock.entry*/"]) {
            for rep in [String::new(),hook.repeat(2)] {
                cases.push((runtime.replace(hook,&rep),true,false));
            }
        }
    }
    for (src,d,h) in cases {
        let result=clock::wire(p,src.clone(),d,h);
        let (data,text)=inputs::wire(p,src.clone(),d,h,action,epoch,reads).unwrap();
        save(out,"preflight",0,&[action as u32,d as u32,flags.len() as u32],&src,result.clone().map(|_|String::new()));
        save(out,"clock",0,&data,&text,result);
    }
}

#[test]
fn harvest() {
    let mut out=String::new();
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture=root.join("../apps/web-fixture/clock/app.contract");
    let original=std::fs::read_to_string(&fixture).unwrap();
    for file in [&fixture,&root.join("tests/clock-tabs.contract"),&root.join("tests/root-repeat.contract"),
        &root.join("tests/clock-frame.contract"),&root.join("tests/fixtures/wall-clock.contract")] {
        let mut raw=contract::compile_path(file).unwrap();
        plan_vectors(&mut out,&Plan::new(&raw),file==&fixture || file.ends_with("wall-clock.contract"));
        if file.ends_with("wall-clock.contract") {
            let mut plan=Plan::new(&raw);
            plan.facts.development=true;
            plan_vectors(&mut out,&plan,false);
        }
        if file==&fixture {
            for i in 0..3 {
                let t=&mut raw.timers[0];
                t.change=i==2; t.wait=if i==1 {1}else{0}; t.tolerance_ms=1;
                let plan=Plan::new(&raw);
                save(&mut out,"requirement",0,&inputs::policies(&plan),"",Ok(clock::requirement(&plan,false).unwrap().into()));
            }
        }
    }
    let mut sources=vec![original.replace("key=draft","key=\"/*clock.release*//*clock.retire*/\""),
        original.replace("after(300, submit)","after(300, submit, wait=frame)"),
        "component App\n  state n = 0\n  action tick\n    n = 1\n  task once mount\n    after(300, tick)\n  view\n    text `${n}` testId=\"n\"\n".into(),
        "component Real\n  state n = 0\n  action next\n    n = n + 1\n  task pulse when n < 3\n    every(20, next)\n  view\n    text `${n}` testId=\"count\"\n".into(),
        include_str!("../tests/clock-frame.contract").replace("every(frame","every(10"),
        "component App:\n  view:\n    text \"none\"\n".into()];
    for (delay,kind) in [(2147483647u32,"after"),(2147483648,"after"),(2592000000,"after"),(2592000000,"every"),(u32::MAX,"after")] {
        sources.push(format!("component App:\n  state n = 0\n  action inc:\n    n = n + 1\n  task later when n < 2:\n    {kind}({delay}, inc)\n  view:\n    text `counter-${{n}}` testId=\"out\"\n"));
    }
    for src in sources {
        let plan=contract::compile(&src).unwrap_or_else(|e|panic!("{src}: {e:?}"));
        plan_vectors(&mut out,&Plan::new(&plan),false);
    }
    for ids in [vec![],vec![0],vec![3,1,0,u32::MAX]] {
        save(&mut out,"handoff",0,&ids,"",Ok(clock::handoff(&ids.iter().map(|&x|x as usize).collect::<Vec<_>>())));
    }
    for frames in [false,true] {
        save(&mut out,"retire",frames as u32,&[],"",Ok(clock::retire(frames).into()));
    }
    let hook="t.at=Infinity;turn(t.f);";
    for rep in [String::new(),hook.repeat(2),hook.to_owned()] {
        let src=include_str!("clock.js").replace(hook,&rep);
        save(&mut out,"interval",0,&[],&src,clock::oracle_interval(&src));
    }
    std::fs::write(std::env::var("VECTORS").unwrap(),out).unwrap();
}
