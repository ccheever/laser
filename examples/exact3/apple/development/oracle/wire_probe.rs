include!(env!("BINDINGS"));
use calls_wire::{AppCallExchange,AppCallInspection};
use serde_json::json;

fn main(){
    let mut seed=13u64;
    let mut count=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut batch=AppCallExchange::<u64>::default();
        batch.work.keys=seed as usize;
        batch.work.turns=i;
        batch.work.ticket_visits=i%4;
        if i%2==0 {batch.cancelled.push(seed);}
        if i%7==0 {batch.cancelled.extend([0,u64::MAX,seed,seed]);}
        if i%3==0 {batch.verdict=Some(exact_engine_api::Verdict::Accepted);}
        if i%5==0 {batch.inspection=Some(AppCallInspection{calls:vec![],turns:vec![seed,0]});}
        let expected=json!({"seq":seed,"appCalls":batch}).to_string();
        let request=calls_wire::AppCalls{seq:seed,app_calls:calls_wire::AppCallRequest::Take};
        // INSERT WRITER
        assert_eq!(expected,output,"{seed}");
        count+=1;
    }
    println!("{count}");
}
