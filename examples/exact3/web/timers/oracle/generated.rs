// Rust's real private emitters supply the expected bytes for each generated case.
use crate::{admission::clock,plan::Plan,timer_inputs as inputs,timer_k as k,turn_work,wall_time};

fn check(input:&str, expected:Result<String,String>, result:i64, status:u8, dst:&[u8]) {
    assert_eq!(status,if expected.is_ok(){0}else{5},"{input:?}");
    let bytes=expected.unwrap_or_else(|err|err);
    assert_eq!(result,bytes.len() as i64,"{input:?}");
    assert_eq!(&dst[..bytes.len()],bytes.as_bytes(),"{input:?}");
}

#[test]
fn generated() {
    let blank=contract::compile("component App:\n  view:\n    text \"empty\"\n").unwrap();
    let blank=Plan::new(&blank);
    let raw=contract::compile(include_str!("../tests/fixtures/wall-clock.contract")).unwrap();
    let plan=Plan::new(&raw);
    let row=plan.resources.iter().find(|r|plan.str(r.source)==wall_time::SOURCE).unwrap();
    let (mut row_data,row_text)=inputs::row(&plan,row,0).unwrap();
    let offset_at=7+row_data[6] as usize*2;
    let (admit_data,admit_text)=inputs::admit(&plan,row);
    let mut fields=Vec::new();
    let mut field_text=String::new();
    inputs::declarations(&plan,&mut fields,&mut field_text);
    let mut ids=vec![0;fields.len()/5];
    let mut buf=vec![0;8192];
    let mut status=[0];
    let hooks=["function turn(body){","$num=s=>{","rows.flatMap(v=>{","t.at=Infinity;turn(t.f);"];
    let noise=["","\n","\0","🌙","\u{1f}","/*clock.entry*/","/*clock.release*/","/*clock.sample*/","/*clock.prepare*/","/*clock.retire*/","/*clock./*clock.entry*/prepare*/"];
    let mut seed=0x1172011u32;
    // Reuse compiled plans. The lowered gate, key and action bytes are
    // constant per plan. All offsets are rebased to the generated runtime.
    let fixture=include_str!("../tests/fixtures/wall-clock.contract");
    let timed=fixture.replace("  view:", "  task pulse when elapsed < 3:\n    every(50, sample)\n  view:");
    let epoch=timed.replace("elapsed = performanceNow()", "elapsed = 1");
    let clocks=[include_str!("../../apps/web-fixture/clock/app.contract"),
                include_str!("../tests/clock-frame.contract"),
                include_str!("../tests/root-repeat.contract"),&timed,&epoch]
        .map(|src|contract::compile(src).unwrap());
    let mut plans=Vec::new();
    for raw in &clocks {
        for dev in [false,true] {
            let mut p=Plan::new(raw);
            p.facts.development=dev;
            assert!(clock::enabled(&p));
            let action=clock::action_clock(&p);
            let epoch=wall_time::reads(&p).contains("epochAtZero");
            let (data,lowered)=inputs::wire(&p,String::new(),false,false,action,epoch,
                |ops|k::web_clock_reads(ops).unwrap()).unwrap();
            plans.push((p,data,lowered));
        }
    }
    let mut results=vec![[0u32;2];plans.len()];
    let markers=["/*clock.entry*/","/*clock.sample*/()=>performance.now()",
        "/*clock.prepare*/","/*clock.release*/","/*clock.retire*/"];
    let mut count=0u32;
    let mut invalid=0u32;
    let mut subsets=Vec::new();
    for i in 0..128u32 {
        let mut p=Plan::new(&raw);
        p.facts.development=i&1!=0;
        let names=wall_time::reads(&plan).iter().enumerate().filter(|(j,_)|i&(1<<j)!=0).map(|(_,s)|s.clone()).collect();
        p.facts.wall_fields.set(names).unwrap();
        subsets.push((p.facts.development as u8,inputs::sample(&p,false),wall_time::sample(&p),
            inputs::sample(&p,true),wall_time::events(&p).unwrap_or_default()));
    }
    let mut reads=Vec::new();
    for id in 0..raw.resources.len() {
        for field in 0..12u16 {
            let mut tmp=raw.clone();
            let mut bytes=vec![exact_plan::Opcode::LoadResource as u8];
            bytes.extend_from_slice(&(id as u32).to_le_bytes());
            if field!=11 {
                bytes.push(exact_plan::Opcode::Field as u8);
                bytes.extend_from_slice(&field.to_le_bytes());
            }
            tmp.code=bytes.into();
            let p=Plan::new(&tmp);
            reads.push((inputs::all(&p),wall_time::reads(&p).clone()));
        }
    }
    let mut bad=row.clone();
    for i in 0..1_000_000u32 {
        seed^=seed<<13;
        seed^=seed>>17;
        seed^=seed<<5;
        let v=seed as usize;
        let noise_a=noise[v%noise.len()];
        let noise_b=noise[(v>>12)%noise.len()];
        let mut src=format!("{noise_a}{seed}\n{noise_b}");
        if i%257==0 {src.clear();}
        for (kind,hook) in hooks.iter().enumerate() {
            let start=src.len();
            src.push_str(&hook[..v%hook.len()]);
            for _ in 0..(v>>5)%4 {src.push_str(hook);}
            src.push_str(noise_b);
            let result=if kind==3 {k::web_clock_interval(src.as_bytes(),&mut buf,&mut status)}
                else {k::web_turn_work_emit(kind as u32,src.as_bytes(),&mut buf,&mut status)}.unwrap();
            let expected=[turn_work::instrument,turn_work::number,turn_work::rows,clock::oracle_interval][kind](&src);
            check(&src,expected,result,status[0],&buf);
            src.truncate(start);
        }
        let header=[seed&1,(seed>>1)&1,0,0,0,0,src.len() as u32];
        let result=k::web_clock_preflight(src.as_bytes(),0,header[0] as u8,0,&mut buf,&mut status).unwrap();
        assert_eq!((result,status[0]),(0,0),"{src:?}");
        let result=k::web_clock_emit(&header,src.as_bytes(),&mut buf,&mut status).unwrap();
        check(&src,clock::wire(&blank,src.clone(),header[0]!=0,header[1]!=0),result,status[0],&buf);
        let which=v%plans.len();
        let (active,template,lowered)=&plans[which];
        let delivery=i&1!=0;
        let handoff=i&2!=0;
        let mut runtime=format!("{seed}\0🌙\n");
        let changed=(v>>8)%markers.len();
        for j in 0..markers.len() {
            let idx=(j+(v>>16))%markers.len();
            let hook=markers[idx];
            if idx==changed {
                match (v>>4)%8 {
                    0=>continue,
                    1=>runtime.push_str(hook),
                    2=>{runtime.push_str(&hook[..(v>>20)%hook.len()]); continue;},
                    3=>runtime.push_str(noise_a),
                    4=>runtime.push_str(noise_b),
                    _=>{}
                }
            }
            runtime.push_str(hook);
        }
        let mut data=template.clone();
        data[0]=delivery.into();
        data[1]=handoff.into();
        data[6]=inputs::len(&runtime);
        let base=data[6];
        for row in data[7..].chunks_exact_mut(8) {
            for end in &mut row[5..] { *end+=base; }
        }
        let expected=clock::wire(active,runtime.clone(),delivery,handoff);
        results[which][expected.is_err() as usize]+=1;
        let context=format!("iteration {i} plan {which} delivery {delivery} handoff {handoff} runtime {runtime:?}");
        let preflight=k::web_clock_preflight(runtime.as_bytes(),data[2] as u8,delivery.into(),
            ((data.len()-7)/8) as u32,&mut buf,&mut status).expect(&context);
        check(&context,expected.as_ref().map(|_|String::new()).map_err(Clone::clone),preflight,status[0],&buf);
        runtime.push_str(lowered);
        let actual=k::web_clock_emit(&data,runtime.as_bytes(),&mut buf,&mut status).expect(&context);
        check(&context,expected,actual,status[0],&buf);
        if i%16==0 {
            let mut bad_src=src.as_bytes().to_vec();
            bad_src.push((128+((i/16)&127)) as u8);
            assert!(std::str::from_utf8(&bad_src).is_err());
            for kind in 0..3 {
                assert_eq!(k::web_turn_work_emit(kind,&bad_src,&mut buf,&mut status).unwrap(),-2,"turn {kind} {bad_src:?}");
            }
            assert_eq!(k::web_clock_interval(&bad_src,&mut buf,&mut status).unwrap(),-2,"interval {bad_src:?}");
            assert_eq!(k::web_clock_preflight(&bad_src,0,0,0,&mut buf,&mut status).unwrap(),-2,"preflight {bad_src:?}");
            assert_eq!(k::web_clock_emit(&header,&bad_src,&mut buf,&mut status).unwrap(),-2,"clock {bad_src:?}");
            assert_eq!(k::web_wall_time_admit(&admit_data,&bad_src,&mut buf,&mut status).unwrap(),-2,"admit {bad_src:?}");
            assert_eq!(k::web_wall_time_emit(&row_data,&bad_src,&mut buf,&mut status).unwrap(),-2,"row {bad_src:?}");
            assert_eq!(k::web_wall_time_reads(&[],&fields,&bad_src,&mut ids).unwrap(),-2,"reads {bad_src:?}");
            assert_eq!(k::web_wall_time_sample(0,&[0,0],&bad_src,&mut buf).unwrap(),-2,"sample {bad_src:?}");
            assert_eq!(k::web_wall_time_events(0,&[],&bad_src,&mut buf).unwrap(),-2,"events {bad_src:?}");
            invalid+=1;
        }
        bad.args.len=seed&1;
        bad.keep=seed&2!=0;
        bad.each.len=(seed>>2)&1;
        bad.placeholder_value.len=(seed>>3)&1;
        let mut a=admit_data.clone();
        a[0]=bad.args.len; a[2]=bad.each.len; a[3]=bad.keep as u32; a[5]=bad.placeholder_value.len;
        let result=k::web_wall_time_admit(&a,admit_text.as_bytes(),&mut buf,&mut status).unwrap();
        check(&format!("{seed}"),wall_time::admit(&plan,&bad).map(|_|String::new()),result,status[0],&buf);
        row_data[offset_at]=match i%32 {
            0..=7=>u32::MAX-i%32, _=>seed
        };
        let result=k::web_wall_time_emit(&row_data,row_text.as_bytes(),&mut buf,&mut status).unwrap();
        check(&format!("{seed}"),wall_time::row(&plan,row,row_data[offset_at] as usize),result,status[0],&buf);
        let (dev,(sdata,stext),sample,(edata,etext),events)=&subsets[v%128];
        let result=k::web_wall_time_sample(*dev,sdata,stext.as_bytes(),&mut buf).unwrap();
        assert_eq!(&buf[..usize::try_from(result).unwrap()],sample.as_bytes(),"seed {seed}");
        let result=k::web_wall_time_events(*dev,edata,etext.as_bytes(),&mut buf).unwrap();
        assert_eq!(&buf[..usize::try_from(result).unwrap()],events.as_bytes(),"seed {seed}");
        let (ops,names)=&reads[v%reads.len()];
        let n=k::web_wall_time_reads(ops,&fields,field_text.as_bytes(),&mut ids).unwrap();
        assert_eq!(n,names.len() as i64,"seed {seed}");
        for (id,name) in ids.iter().zip(names) {
            let at=*id as usize*5;
            assert_eq!(&field_text[fields[at+3] as usize..fields[at+4] as usize],name,"seed {seed}");
        }
        count+=1;
    }
    assert!(results.iter().all(|pair|pair[0]>0 && pair[1]>0),"{results:?}");
    let ok:u32=results.iter().map(|x|x[0]).sum();
    let refused:u32=results.iter().map(|x|x[1]).sum();
    std::fs::write(std::env::var("GENERATED").unwrap(),
        format!("{count} {invalid} {} {ok} {refused}",results.len())).unwrap();
}

#[test]
fn bypass(){
    let good=crate::forwarding::matches_reference();
    let bad=crate::skipped::matches_reference();
    let backed=crate::rust_backed::matches_reference();
    assert!(good.iter().all(|&x|x==(true,true)),"{good:?}");
    assert!(bad.iter().all(|&x|x==(false,false)),"{bad:?}");
    assert!(backed.iter().all(|&x|x==(true,false)),"{backed:?}");
    assert_eq!(good.len(),bad.len());
    std::fs::write(std::env::var("BYPASS").unwrap(),format!("{} {}",bad.len(),backed.len())).unwrap();
}

// Exercise the same offsets and indices through the adapter and Rust.
#[test]
fn wide_values() {
    let fixture=include_str!("../tests/fixtures/wall-clock.contract");
    let mut compared=0;
    let mut differences=Vec::new();
    for action in [false,true] {
        for enabled in [false,true] {
            let mut src=fixture.to_string();
            if !action { src=src.replace("elapsed = performanceNow()","elapsed = 1"); }
            if enabled { src=src.replace("  view:", "  task pulse when elapsed < 3:\n    every(50, sample)\n  view:"); }
            let raw=contract::compile(&src).unwrap();
            for dev in [false,true] {
                let mut plan=Plan::new(&raw);
                plan.facts.development=dev;
                for r in plan.resources.iter().filter(|r|plan.str(r.source)==wall_time::SOURCE) {
                    for offset in [u32::MAX as usize,1usize<<32] {
                        let want=wall_time::row(&plan,r,offset);
                        let got=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||crate::forwarding::wall_time::row(&plan,r,offset)));
                        if got.ok()!=Some(want) { differences.push(format!("row {offset} action {action} enabled {enabled} development {dev}")); }
                        compared+=1;
                    }
                }
            }
        }
    }
    for id in [u32::MAX as usize,1usize<<32,usize::MAX] {
        let want=clock::handoff(&[id]);
        let got=std::panic::catch_unwind(||crate::forwarding::clock::handoff(&[id]));
        if got.ok()!=Some(want) { differences.push(format!("handoff {id}")); }
        compared+=1;
    }
    assert!(differences.is_empty(),"{}/{compared} mismatches: {differences:?}",differences.len());
    std::fs::write(std::env::var("WIDE_VALUES").unwrap(),compared.to_string()).unwrap();
}
