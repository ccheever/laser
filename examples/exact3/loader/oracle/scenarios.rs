use exact_engine_api::*;
use exact_loader::*;
use exact_loader::faults::*;
mod tests {
    use super::*;
    include!("stub.rs");
}
use tests::Stub;

fn lit(bytes:&[u8])->String {
    format!("b\"{}\"",bytes.iter().map(|b|format!("\\x{b:02x}")).collect::<String>())
}
fn history(){
    let mut loaded=Loaded::new(Stub::default(),Faults::default(),1024);
    loaded.engine.ask("GET",false);
    let work=loaded.take_work().pop().unwrap();
    let r=Reply::Response{status:200,body:vec![],headers:vec![]};
    assert_eq!(loaded.deliver(&work.capability,r.clone()),Verdict::Accepted);
    loaded.set_now(42);loaded.set_now(1);
    println!("pub fn test_loader_history() -> bool:\n\tfacets no_gc, fuel\n\tvar h: FixedArray[u64, 32]=fixed_new()");
    println!("\tlet a=loader_clock(edit h: h.as_mut_slice(), now: 42, settle: false)");
    println!("\tif loader_clock(edit h: h.as_mut_slice(), now: 1, settle: false)!={}: return false",loaded.now());
    for i in 0..8 {
        assert_eq!(loaded.deliver(&work.capability,r.clone()),Verdict::Consumed);
        let total=loaded.next_turn_index();
        println!("\tif loader_refuse(edit h: h.as_mut_slice(), engine: 0)!={}: return false",total-1);
        loaded.forget_turns(total);
        println!("\tlet d{i}=loader_prune(edit h: h.as_mut_slice(), before: {total}, total: {total}, engine_before: 0, engine: 0)");
        println!("\tif h[6]!={}: return false",loaded.retained_refused_len());
    }
    println!("\treturn loader_next(h: h.as_slice(), engine: 0)=={}\n",loaded.next_turn_index());
}
fn main(){
    history();
    traffic();
    let data:toml::Value=toml::from_str(include_str!("../cases.toml")).unwrap();
    for (i,c) in data["case"].as_array().unwrap().iter().enumerate(){
        println!("pub fn test_loader_faults_{i}() -> bool:\n\tfacets no_gc, fuel");
        let mut blob=vec![];
        let mut words=vec![];
        let mut rows=vec![];
        for (k,t) in c["table"].as_array().unwrap().iter().enumerate(){
            let prefix=t["prefix"].as_str().unwrap();
            let method=t.get("method").map(|v|v.as_str().unwrap());
            let times=t.get("times").map(|v|v.as_integer().unwrap() as u32);
            let delay=t.get("after").map_or(0,|v|v.as_integer().unwrap() as u64);
            let park=t.get("park").is_some_and(|v|v.as_bool().unwrap());
            let p=blob.len();blob.extend(prefix.bytes());
            let m=blob.len();blob.extend(method.unwrap_or("").bytes());
            words.extend([p as u64,prefix.len() as u64,m as u64,method.map_or(4294967295,|m|m.len() as u64),times.map_or(u64::MAX,u64::from),delay,park as u64,k as u64+3,0,0]);
            rows.push(Row{prefix:prefix.into(),method:method.map(Into::into),action:Action::Answer(Reply::Response{status:200,headers:vec![],body:vec![k as u8]}),after:delay,park,times});
        }
        let mut faults=Faults::new(rows).unwrap();
        let mut loader=Loader::new(1024);
        let mut e=Stub::default();
        println!("\tlet blob={}\n\tvar rows: FixedArray[u64, {}]=fixed_new()\n\tvar pend: FixedArray[u64, 3]=fixed_new()",lit(&blob),words.len());
        for (j,w) in words.iter().enumerate(){println!("\trows[{j}]={w}");}
        println!("\tif loader_faults(edit rows: rows.as_mut_slice(), blob:)!={}: return false",words.len()+4);
        for (j,t) in c["requests"].as_array().unwrap().iter().enumerate(){
            if let Some(pass)=t.get("pass") {
                let p=pass.as_str().unwrap();
                println!("\tif loader_pass(edit rows: rows.as_mut_slice(), blob:, prefix: {})!={}: return false",lit(p.as_bytes()),faults.pass(p));
            }
            if let Some(url)=t.get("url") {
                let url=url.as_str().unwrap();
                let method=t.get("method").map_or("GET",|m|m.as_str().unwrap());
                let now=t.get("now").map_or(0,|v|v.as_integer().unwrap() as u64);
                let before=faults.hits();
                e.ask_url(method,url,t.get("forced").is_none_or(|v|v.as_bool().unwrap()));
                faults.clock(now);loader.pump(&mut e,&mut faults,now);
                let hits=faults.hits();
                let action=hits.iter().zip(before).position(|(a,b)|*a!=b).map_or(0,|p|p+3);
                println!("\tif loader_fault_start(edit rows: rows.as_mut_slice(), blob:, url: {}, method: {}, now: {now}, edit pending: pend.as_mut_slice())!={action}: return false",lit(url.as_bytes()),lit(method.as_bytes()));
                if action!=0{
                    let settled=faults.settle(now);
                    let status=if !settled.parked.is_empty(){2}else if settled.completed.is_empty(){0}else{3};
                    println!("\tif loader_fault_settle(due: pend[1], now: {now}, park: pend[2]!=0, live: true, failed: false, release: false)!={status}: return false");
                }
            }
            if let Some(v)=t.get("settle"){
                let now=v.as_integer().unwrap() as u64;
                let result=faults.settle(now);let status=if !result.parked.is_empty(){2}else if result.completed.is_empty(){0}else{3};
                println!("\tif loader_fault_settle(due: pend[1], now: {now}, park: pend[2]!=0, live: true, failed: false, release: false)!={status}: return false");
            }
            if t.get("release").is_some(){
                let parked=faults.settle(0).parked;
                let ok=faults.release(&parked.last().unwrap().1).is_ok();
                println!("\tlet release{j}=loader_fault_settle(due: 0, now: 0, park: true, live: true, failed: false, release: true)\n\tif (release{j}==3)!={ok}: return false");
            }
        }
        for (k,h) in faults.hits().iter().enumerate(){println!("\tif rows[{}]!={h}: return false",10*k+8)}
        println!("\treturn true\n");
    }
}

fn traffic(){
    for (i,(status,cc,now)) in [
        (200,"max-age=2",1999),(200,"max-age=2",2000),(200,"max-age=1, stale-while-revalidate=10",2000),
        (200,"max-age=1, stale-while-revalidate=10, must-revalidate",2000),
        (206,"max-age=60",1),(404,"max-age=60",1),(200,"no-store, max-age=60",1),
        (200,"max-age=20, max-age=10",1),(200,"max-age=\"22\"",1),(200,"max-age=18446744073709551615",42),
        (200,"max-age=18446744073709551616",42),(200,"max-age=60, no-cache",1)
    ].into_iter().enumerate(){
        let mut transport=Faults::default();
        let mut e=Stub::default();
        let mut l=Loader::new(1024);
        e.ask("GET",false);
        l.pump(&mut e,&mut transport,0);
        let x=transport.take_started().pop().unwrap().capability;
        let reply=Reply::Response{status,headers:vec![("Cache-Control".into(),cc.into())],body:b"ok".to_vec()};
        let first=l.complete(&x,reply.clone(),0) as u32;
        let duplicate=l.complete(&x,reply,0) as u32;
        l.pump(&mut e,&mut transport,0);
        e.ask("GET",false);
        l.pump(&mut e,&mut transport,now);
        let sent=transport.take_started().len();
        let op=match (sent,e.delivered.len()){(1,1)=>1,(0,2)=>3,(1,2)=>5,_=>unreachable!()};
        println!("pub fn test_loader_traffic_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn loader_trace(value: {}, code: {status}, at: {now}, first: {first}, duplicate: {duplicate}, expected: {op})\n",lit(format!("Cache-Control{cc}").as_bytes()));
    }
}
