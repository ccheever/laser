use exact_apple_tool::{Failure, Result, launch::{self,Mark,Command,Launch,ROUNDS,not_slower}};
use serde_json::{Value,json};
use crate::k;
include!("private_launch.rs");
include!("lines_of.rs");

fn frame(w:&mut Vec<u8>,s:&str){
    w.extend((s.len() as u32).to_le_bytes());w.extend(s.as_bytes());
}
fn wire(rows:&[Launch])->Vec<u8>{
    let mut v=Vec::new();
    for l in rows {
        v.extend((l.round as u64).to_le_bytes());
        v.extend((l.arm as u32).to_le_bytes());
        for s in [&l.asked,&l.mark.launch,&l.mark.product]{frame(&mut v,s)}
        for f in [l.mark.process_start,l.mark.present_target,l.mark.ms]{v.extend(f.to_bits().to_le_bytes())}
    }
    v
}
fn text(d:&[u64],load:[f64;3])->String{
    let mut buf=vec![0;20000];
    let n=k::at_measure_lines_of(&load.map(f64::to_bits),d,&mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
fn values(v:&Value)->Vec<u64>{
    ["core","current","difference"].into_iter().flat_map(|key|{
        let r=&v[key];
        r["samplesMs"].as_array().unwrap().iter().chain([&r["medianMs"],&r["spreadMs"]])
            .map(|x|x.as_f64().unwrap_or(f64::NAN).to_bits())
    }).collect()
}
fn check_words(got:&[u64],exp:&[u64]){
    assert_eq!(got.len(),exp.len());
    for (&x,&y) in got.iter().zip(exp){
        if f64::from_bits(y).is_nan(){assert!(f64::from_bits(x).is_nan())}
        else{assert_eq!(x,y)}
    }
}
pub fn run(n:usize) {
    let mut seed=1190u64;
    let mut random=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed};
    let mut count=0;
    for i in 0..n {
        let rnd=random();
        let id=match i%7 {
            0=>format!("{:08X}-{rnd:016x}",rnd as u32),
            1=>format!("com.example.{rnd}"),2=>"stage".into(),3=>"launch".into(),
            4=>format!("{rnd:040x}"),5=>format!("{:08x}-1111-2222-3333-{:012x}",rnd as u32,rnd>>16),
            _=>String::from_utf8_lossy(&rnd.to_le_bytes()).into_owned()
        };
        assert_eq!(k::at_measure_identifier(id.as_bytes()).unwrap(),is_identifier(&id),"{i} {id:?}");
        assert_eq!(k::at_measure_bundle(id.as_bytes()).unwrap(),is_bundle_identifier(&id),"{i} {id:?}");
        let args=vec![id.clone(),if rnd&16!=0{"launch".into()}else{"?".into()}];
        let mut cmd=vec![];for a in &args{frame(&mut cmd,a)}
        assert_eq!(k::at_measure_command_of(&cmd).unwrap(),Command::of(&args).map_or(u32::MAX,|a|a as u32),"{i} {args:?}");
        let depth=match i%1024{0=>126,1=>127,2=>128,_=>(rnd%5)as usize};
        let mut raw=format!(r#"exact-launch-mark {{"launch":"x","product":"p{rnd}","processStartUnix":1,"presentTargetUnix":2,"launchProxyMs":1000,"extra":{}0{} }}"#,"[".repeat(depth),"]".repeat(depth)).into_bytes();
        match i%12 {
            0=>raw.clear(),
            1=>raw.extend(b"\n!"),
            2=>raw.truncate(rnd as usize%raw.len()),
            3=>{let p=rnd as usize%raw.len();raw[p]=(i/12)as u8},
            4=>raw.splice(25..25,[0xff]).for_each(drop),
            5=>raw.extend(b"\r"),
            6=>{raw.pop();raw.extend(br#","product":"a\u0062"}"#)},
            7=>{raw.pop();raw.extend(br#","launch":false}"#)},
            8=>{raw.pop();raw.extend(br#","launchProxyMs":null}"#)},
            9=>{raw.pop();raw.extend(b",\n\"launchProxyMs\":-0.0}")},
            _=>()
        }
        if i%31!=0{raw.push(10)}
        let line=String::from_utf8_lossy(&raw);
        let mut scratch=vec![0;line.len()];
        let mut fields=[0;4];
        let tag=k::at_measure_console(line.as_bytes(),b"x",&mut scratch,&mut fields).unwrap();
        let mut held=vec![0;line.len()];let mut state=[0;6];
        assert_eq!(k::at_measure_receive(line.as_bytes(),b"x",&mut state,&mut held,&mut scratch).unwrap(),0);
        let code=match mark_in(&line,"x"){
            None=>0,
            Some(Ok(m))=>{
                assert_eq!(fields,[m.process_start.to_bits(),m.present_target.to_bits(),m.ms.to_bits(),m.product.len() as u64],"{i} {line:?}");
                assert_eq!(&scratch[..m.product.len()],m.product.as_bytes());
                assert_eq!(&state[2..],fields);assert_eq!(&held[..m.product.len()],m.product.as_bytes());7
            }
            Some(Err(e))=>{
                let msg=String::from(e);
                1+["no processStartUnix","no presentTargetUnix","no launchProxyMs","difference is not","cut a launch","mark of another"].iter().position(|s|msg.contains(s)).unwrap() as u32
            }
        };
        assert_eq!(tag,code,"{i} {line:?}");
        assert_eq!(state[0],(code==7) as u64);assert_eq!(state[1],if code==7{0}else{code as u64});
        let mut launches=Vec::new();
        let rows=if i%128==0 {22} else {1+(i%3)};
        for (j,(round,arm)) in launch::schedule().into_iter().take(rows).enumerate(){
            let start=20.*(j+1)as f64;
            let mut l=Launch{round,arm,asked:id.clone(),mark:Mark{launch:id.clone(),product:arm.product().into(),process_start:start,present_target:start+1.,ms:(rnd as u32%10000) as f64}};
            if j+1==rows && rows!=22{match i%6{
                1=>l.mark.launch.push('x'),2=>l.mark.product.clear(),3=>l.round=usize::MAX,
                4=>l.mark.process_start=1.,5=>l.arm=Arm::Current,_=>()
            }}
            launches.push(l);
        }
        let bytes=wire(&launches);
        let mut out=[0;36];
        let tag=k::at_measure_series(&bytes,true,&mut out).unwrap();
        match launch::statistics(&launches).map_err(String::from){
            Ok(v)=>{assert_eq!(tag,0);check_words(&out,&values(&v));
                let load=[rnd as f64/1024.,0.125,-0.0];
                assert_eq!(text(&out,load),lines_of(load,&v).join("\n"),"{i} {launches:?}");
            }
            Err(e)=>{
                let why=["out of the reading","answered with","reported a product","not process-cold","a reading is"].iter().position(|s|e.contains(s)).unwrap() as u64+1;
                assert_eq!(tag,if why==5{why}else{((rows as u64)<<32)|why},"{i} {launches:?}");
            }
        }
        count+=1;
    }
    println!("launch {count}");
}


pub fn boundaries(){
    let mut seen=0;
    for x in [0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),
            -f64::from_bits(1),f64::MAX,-f64::MAX,0.125,0.375,0.0625,0.1875]{
        for slot in 0..10 {
            let mut samples=[1.;10];samples[slot]=x;
            let mut d=[0;12];
            assert!(k::at_measure_distribution(&samples.map(f64::to_bits),&mut d).unwrap());
            let official=launch::distribution(&samples);
            for j in 0..12 {
                let v=if j<10{&official["samplesMs"][j]}else if j==10{&official["medianMs"]}else{&official["spreadMs"]};
                assert_eq!(*v,json!(f64::from_bits(d[j])));
            }
            let mut sorted=samples;sorted.sort_by(f64::total_cmp);
            check_words(&d[0..10],&samples.map(f64::to_bits));
            check_words(&d[10..],&[((sorted[4]+sorted[5])/2.).to_bits(),(sorted[9]-sorted[0]).to_bits()]);
            seen+=1;
        }
        for j in 0..3{
            let mut raw=[1.,2.,1000.];raw[j]=x;
            let [s,t,m]=raw;
            let v=json!({"processStartUnix":s,"presentTargetUnix":t,"launchProxyMs":m});
            let r=Mark::read(&v,"core","x").map_err(String::from);
            let result=k::at_measure_mark(s.to_bits(),t.to_bits(),m.to_bits()).unwrap();
            let code=match r {Ok(_)=>0,Err(e)=>1+["no processStartUnix","no presentTargetUnix","no launchProxyMs","difference is not"].iter().position(|w|e.contains(w)).unwrap() as u32};
            assert_eq!(result,code,"{x:?} slot {j}");
            seen+=1;
        }
        for (median,spread) in [(x,0.),(0.,x)] {
            let v=json!({"difference":{"medianMs":median,"spreadMs":spread}});
            let want=if x.is_finite(){not_slower(&v).is_ok()}else{median<=spread};
            assert_eq!(k::at_not_slower(median.to_bits(),spread.to_bits()).unwrap(),want);
            seen+=1;
        }
        let mut words=[x.to_bits();36];
        let v=json!({"samplesMs":[x,x,x,x,x,x,x,x,x,x],"medianMs":0.,"spreadMs":1.});
        for b in [0,12,24]{words[b+10]=0;words[b+11]=1f64.to_bits()}
        let reading=json!({"core":v,"current":v,"difference":v});
        let load=[x,x,x];
        assert_eq!(text(&values(&reading),load),lines_of(load,&reading).join("\n"),"load {x:?}");
        seen+=1;
        for (s,t) in [(x,1.),(1.,x)]{
            let row=|i:usize,arm:Arm,start,target|Launch{round:0,arm,asked:"x".into(),
                mark:Mark{launch:"x".into(),product:arm.product().into(),process_start:start,present_target:target,ms:x}};
            let rows=[row(0,Arm::Current,1.,t),row(1,Arm::Core,s,2.)];
            let expected=launch::statistics(&rows).map_err(String::from).unwrap_err();
            let error=k::at_measure_series(&wire(&rows),true,&mut [0;36]).unwrap();
            assert_eq!(error as u32,if expected.contains("not process-cold"){4}else{5});
            seen+=1;
        }
    }
    println!("float_edges {seen}");
}

pub fn fixed(){
    let mut lines=String::new();
    for (load,delta) in [([1.5,2.25,3.],0.),([0.125,0.375,-0.],70.)]{
        let rows:Vec<_>=launch::schedule().into_iter().enumerate().map(|(i,(round,arm))|{
            let ms=if arm==Arm::Core{100.+round as f64+delta}else{120.};
            Launch{round,arm,asked:"x".into(),mark:Mark{product:arm.product().into(),launch:"x".into(),process_start:i as f64*10.,present_target:i as f64*10.+1.,ms}}
        }).collect();
        let v=launch::statistics(&rows).unwrap();
        lines+=&json!([wire(&rows),load.map(f64::to_bits),values(&v),lines_of(load,&v).join("\n")]).to_string();
        lines+="\n";
    }
    std::fs::write("launch-fixed.jsonl",lines).unwrap()
}
