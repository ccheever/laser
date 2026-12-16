use exact_apple_tool::{root,ledger,build,failure,Failure,Result};
#[path="apple/tool/src/ratchets.rs"] mod sizing;
mod phone;
use exact_apple_tool::launch::*;
use serde_json::json;

fn main() {
    texts();
    sizing::harvest();
    sizing::documents();
    readings();
    phone::harvest();
    phone::driver();
    let order = schedule();
    for index in (0..=order.len()).chain([u32::MAX as usize]) {
        let answer = order.get(index).map(|(r,a)| 2 * *r as u32 + *a as u32).unwrap_or(u32::MAX);
        println!("{}", json!(["schedule",index,answer]));
    }
}

fn bits(x: f64) -> u64 { x.to_bits() }
fn readings() {
    for (m,s) in [(-16.,40.),(40.,40.),(41.,40.),(0.,0.),(1.,0.)] {
        let v=json!({"difference":{"medianMs":m,"spreadMs":s}});
        println!("{}",json!(["slow",bits(m),bits(s),not_slower(&v).is_ok()]));
    }
    for (s,t,m) in [(0.,2.,1.),(-1.,2.,1.),(1.,0.,1.),(1.,2.,0.),(1.,2.,1000.),(1.,2.,1000.011),
                    (1.,2.,999.989),(1.,2.,999.99),(1.,2.,1000.01),(1796319769.6768,1796319771.1077776,1430.9775829315186)] {
        let v=json!({"processStartUnix":s,"presentTargetUnix":t,"launchProxyMs":m});
        let code=match Mark::read(&v,"core","x").map_err(String::from) {
            Ok(_)=>0,Err(e)=>["the launch mark has no processStartUnix","the launch mark has no presentTargetUnix",
                "the launch mark has no launchProxyMs","the launch mark's difference is not its two times'"].iter().position(|x|*x==e).unwrap()+1
        };
        println!("{}",json!(["mark",bits(s),bits(t),bits(m),code]));
    }
    let mut rng=1190u64;
    for trial in 0..22 {
        let mut all=Vec::new();
        for (i,(round,arm)) in schedule().into_iter().enumerate() {
            let start=1020.+20.*i as f64;
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let ms=match (trial,arm,round) {
                (0,_,0)=>9000.,(0,Arm::Core,n)=>n as f64,(0,_,n)=>121.-2.*n as f64,
                (1,_,_)=>100.,(2,Arm::Core,n)=>100.+n as f64,(2,_,_)=>120.,
                (3,Arm::Core,_)=>150.,(3,_,_)=>100., _ => (rng>>42) as f64/1024.
            };
            let asked=format!("{}-cold-{round}-a",arm.name());
            let mark=Mark{product:arm.product().into(),launch:asked.clone(),process_start:start,present_target:start+ms/1000.,ms};
            all.push(Launch{round,arm,asked,mark});
        }
        let report=statistics(&all).unwrap();
        let mut observed=all.iter();
        let live=read(|arm,asked|{
            let row=observed.next().unwrap();
            assert_eq!(arm.name(),row.arm.name());
            Ok(Mark{launch:asked.into(),..row.mark.clone()})
        }).unwrap();
        assert_eq!(report,live);
        assert!(observed.next().is_none());
        if trial==0 { println!("{}",json!(["text",9,report.get("pairing").unwrap()])); }
        let mut expected=vec![];
        for key in ["core","current","difference"] {
            let d=&report[key];
            expected.extend(d["samplesMs"].as_array().unwrap().iter().map(|x| bits(x.as_f64().unwrap())));
            expected.push(bits(d["medianMs"].as_f64().unwrap()));
            expected.push(bits(d["spreadMs"].as_f64().unwrap()));
        }
        println!("{}",json!(["stats",all.iter().map(|x|bits(x.mark.ms)).collect::<Vec<_>>(),expected]));
        if trial!=1 {continue}
        for (idx,change) in [(0,0),(1,0),(3,1),(0,2),(7,3),(0,4),(9,5),(3,6),(1,7),(2,8),(22,9)] {
            let mut seeded=all.clone();
            if idx==22 {seeded.push(all[0].clone());}
            let row=&mut seeded[idx];
            match change {
                1=>row.round=2,2=>row.arm=Arm::Core,3=>row.mark.launch=all[6].asked.clone(),
                4=>row.mark.product="core".into(),5=>row.mark.process_start=all[8].mark.present_target-0.001,
                6=>row.mark.process_start=all[2].mark.present_target,7=>row.mark.product="seed".into(),
                8=>row.mark.launch.push('x'),_=>()
            }
            let code=match statistics(&seeded).map_err(String::from) {
                Ok(_)=>0,Err(e)=>["is launch","mark of another","reported a product","not process-cold"].iter().position(|x|e.contains(x)).unwrap()+1
            };
            let row=&seeded[idx];
            let before=if idx==0 {f64::NEG_INFINITY} else {all[idx-1].mark.present_target};
            println!("{}",json!(["admit",idx,row.round,row.arm as u32,row.asked,row.mark.launch,row.mark.product,bits(row.mark.process_start),bits(before),code]));
        }
        for n in [0,1,20,21] {
            println!("{}",json!(["short",n,statistics(&all[..n]).is_ok()]));
        }
    }
}

fn texts() {
    for (i,text) in [Arm::Core.name(),Arm::Current.name(),Arm::Core.product(),Arm::Current.product(),
            Command::Stage.verb(),Command::Launch.verb(),PHONE,REFUSED,BOUNDARY].into_iter().enumerate() {
        println!("{}",json!(["text",i,text]));
    }
}
