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
    // Equal length and a shared prefix do not make two hooks interchangeable.
    // Include exact-fit, truncated and adjacent hooks at UTF-8 boundaries.
    let raw=contract::compile("component App:\n  view:\n    text \"empty\"\n").unwrap();
    let blank=Plan::new(&raw);
    for src in ["/*clock.entrX*/", "/*clock.entry*", "!/*clock.entry*/",
                "🌙/*clock.entrX*//*clock.entry*//*clock.entry*/🌙",
                "/*clock.preparE*//*clock.prepare*//*clock.releasE*//*clock.release*/",
                "/*clock.samplE*//*clock.sample*//*clock.retirE*//*clock.retire*/",
                "!/*clock./*clock.entry*/prepare*/"] {
        let (data,text)=inputs::wire(&blank,src.to_owned(),false,false,false,false,reads).unwrap();
        save(&mut out,"clock",0,&data,&text,clock::wire(&blank,src.to_owned(),false,false));
    }
    for ids in [vec![],vec![0],vec![3,1,0,u32::MAX]] {
        save(&mut out,"handoff",0,&ids,"",Ok(clock::handoff(&ids.iter().map(|&x|x as usize).collect::<Vec<_>>())));
    }
    for ids in [vec![1usize<<32],vec![u32::MAX as usize,1usize<<32,0,usize::MAX]] {
        let pairs=ids.iter().flat_map(|&i|[i as u32,(i>>32) as u32]).collect::<Vec<_>>();
        save(&mut out,"handoff",1,&pairs,"",Ok(clock::handoff(&ids)));
    }
    let epoch_src=include_str!("../tests/fixtures/wall-clock.contract")
        .replace("elapsed = performanceNow()", "elapsed = 1");
    let runtime="/*clock.entry*/A/*clock.sample*/()=>performance.now()B/*clock.prepare*/C/*clock.release*/D/*clock.retire*/E";
    for (src,epoch) in [("component App:\n  view:\n    text \"none\"\n".into(),false),
                        (epoch_src.clone(),true),
                        (epoch_src.replace("  view:", "  task pulse when elapsed < 3:\n    every(50, sample)\n  view:"),true)] {
        let raw=contract::compile(&src).unwrap();
        for dev in [false,true] {
            let mut plan=Plan::new(&raw);
            plan.facts.development=dev;
            assert!(!clock::action_clock(&plan));
            assert_eq!(wall_time::reads(&plan).contains("epochAtZero"),epoch);
            let (data,text)=inputs::wire(&plan,runtime.into(),false,false,false,epoch,reads).unwrap();
            let result=clock::wire(&plan,runtime.into(),false,false);
            assert_eq!(result.as_ref().unwrap().contains("function sessionElapsed()"),epoch);
            save(&mut out,"clock",0,&data,&text,result);
        }
    }
    for frames in [false,true] {
        save(&mut out,"retire",frames as u32,&[],"",Ok(clock::retire(frames).into()));
    }
    let hook="t.at=Infinity;turn(t.f);";
    for rep in [String::new(),hook.repeat(2),hook.to_owned()] {
        let src=include_str!("clock.js").replace(hook,&rep);
        save(&mut out,"interval",0,&[],&src,clock::oracle_interval(&src));
    }
    wall(&mut out);
    std::fs::write(std::env::var("VECTORS").unwrap(),out).unwrap();
}

fn wall_vectors(out:&mut String,p:&Plan) {
    let mut data=inputs::all(p);
    let count=data.len() as u32;
    let mut text=String::new();
    inputs::declarations(p,&mut data,&mut text);
    let names=wall_time::reads(p).iter().cloned().collect::<Vec<_>>();
    save(out,"reads",count,&data,&text,Ok(names.join("\0")));
    for r in &p.resources {
        if p.str(r.source)!=wall_time::SOURCE {continue;}
        let (data,text)=inputs::admit(p,r);
        save(out,"admit",0,&data,&text,wall_time::admit(p,r).map(|_|String::new()));
        for offset in [0,13] {
            let (data,text)=inputs::row(p,r,offset).unwrap();
            save(out,"row",0,&data,&text,wall_time::row(p,r,offset));
        }
    }
    for events in [false,true] {
        let (data,text)=inputs::sample(p,events);
        let (name,value)=if events {("events",wall_time::events(p).unwrap_or_default())}else{("sample",wall_time::sample(p))};
        save(out,name,p.facts.development as u32,&data,&text,Ok(value));
    }
}

fn wall(out:&mut String) {
    use exact_plan::{Opcode, TypeKind, ResourcesId, StrId, LocalesRow, TextsRange, ArgsRow, ArgsRange, asm, Code, Value};
    let mut raw=contract::compile(include_str!("../tests/fixtures/wall-clock.contract")).unwrap();
    wall_vectors(out,&Plan::new(&raw));
    let index=raw.resources.iter().position(|r|raw.str(r.source)=="exactTime").unwrap();
    let r=raw.resources[index].clone();
    let ty=raw.types[r.ty.0 as usize].clone();
    let p=Plan::new(&raw);
    let max=u32::MAX as usize;
    for resource in p.resources.iter().filter(|r|p.str(r.source)==wall_time::SOURCE) {
        for offset in [max-6,max-5,max-1,max,max+1,max+2,usize::MAX-6] {
            let (data,text)=inputs::row(&p,resource,offset).unwrap();
            save(out,"row",(offset>>32) as u32,&data,&text,wall_time::row(&p,resource,offset));
        }
    }
    for i in 0..9 {
        let mut bad=raw.clone();
        let row=&mut bad.resources[index];
        let field=&mut bad.fields[ty.fields.start as usize];
        match i {
            0=>row.args.len=1,
            1=>bad.types[r.ty.0 as usize].kind=TypeKind::Number,
            2=>row.each.len=1,
            3=>row.keep=true,
            4=>row.placeholder=Some(ResourcesId(0)),
            5=>row.placeholder_value.len=1,
            6=>bad.strings.set(field.name.0 as usize,"unknown🌙"),
            7=>bad.types[field.ty.0 as usize].kind=TypeKind::Bool,
            _=>{
                let field=bad.fields[ty.fields.start as usize..][..ty.fields.len as usize].iter()
                    .find(|f|bad.types[f.ty.0 as usize].kind==TypeKind::String).unwrap();
                bad.types[field.ty.0 as usize].kind=TypeKind::Bool;
            }
        }
        let p=Plan::new(&bad);
        let row=&p.resources[index];
        let (data,text)=inputs::admit(&p,row);
        save(out,"admit",0,&data,&text,wall_time::admit(&p,row).map(|_|String::new()));
        save(out,"row",0,&data,&text,wall_time::row(&p,row,0));
    }
    for name in ["fr-CA","en-US"] {
        let id=StrId(raw.strings.len() as u32);
        raw.strings.push(name);
        raw.locales.push(LocalesRow{name:id,rtl:false,format:id,texts:TextsRange{start:0,len:0}});
    }
    for gates in 0..=3 {
        if gates>0 {
            let mut a=asm::Asm::new();
            a.bool(gates==1);
            let code=a.finish();
            let offset=raw.code.len() as u32;
            raw.code.to_mut().extend_from_slice(&code);
            raw.args.push(ArgsRow{expr:Code{offset,len:code.len() as u32}});
        }
        raw.resources[index].gate=ArgsRange{start:raw.args.len() as u32-gates,len:gates};
        let mut p=Plan::new(&raw);
        p.facts.development=true;
        p.facts.viewport_bake.insert(r.name.0,(Value::Record(vec![Value::Bool(true),Value::Number(9.)].into()),gates==1));
        wall_vectors(out,&p);
    }
    raw.resources[index].gate.len=0;
    for selected in (0..ty.fields.len).chain([u32::MAX,65535,65536]) {
        let mut bytes=vec![];
        if selected!=65536 {
            bytes.push(Opcode::LoadResource as u8);
            bytes.extend((index as u32).to_le_bytes());
            if selected!=u32::MAX {
                bytes.push(Opcode::Field as u8);
                bytes.extend((selected as u16).to_le_bytes());
            }
        }
        raw.code=bytes.into();
        wall_vectors(out,&Plan::new(&raw));
    }
}
