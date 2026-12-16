#![allow(dead_code,unused_variables,unused_assignments)]
use std::time::Duration;
#[path="abi/gate.rs"] mod k;

struct Cost { build_seconds:f64 }
struct Verdict { cost:Cost,budget_misses:Vec<BudgetMiss> }
struct ProcessorConfirmation { observed_ms:u64, deps_files:usize, reason:String }
struct BudgetMiss {
    unit:String, observed_ms:u64, measured_ms:u64, budget_ms:u64, deps_files:usize,
    confirmation:Option<ProcessorConfirmation>,
}
struct Unit { id:String, measured_ms:Option<u64> }
impl Unit { fn price(&self)->u64 {self.measured_ms.unwrap()} }
struct Output { success:bool, timed_out:bool, log:String }
struct Options { build_budget:Duration }
/*TAIL*/

fn main(){
    let count=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let record=std::env::args().nth(2).is_some();
    let mut buf=vec![0;65000];
    let mut seed=934727239u64;
    let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);seed};
    let mut notes=0;
    let mut failed=0;
    for i in 0..count {
        let unit=Unit{id:"unit λ".into(),measured_ms:Some(11)};
        let unit_ms=if i<2 {0} else {next()};
        let unit_wall_ms=match i%6 {1=>120001,0=>0,_=>120000};
        let over=i%6==5;
        let over_wall=unit_wall_ms>120000;
        let budget_ms=9;
        let confirmation=if (i/6)%2==1 {Some(0usize)} else {None};
        let build_stop=if i%6==2 {Some(if i%12==2 {"while building"} else {"before starting the build of"})} else {None};
        let output=Output{success:i%6!=4,timed_out:matches!(i%6,2|3),
            log:if i>24 && i%50000==27 {"x".to_owned()+&"🦀".repeat(12000)}
                else if i%4==0 {String::new()} else {"α\nx".to_owned()}};
        let files=if i==1 {0} else {next() as usize};
        let old_cpu=next();
        let old_files=next() as usize;
        let options=Options{build_budget:match (i/6)%4 {
            0=>Duration::from_millis(3),1=>Duration::from_millis(1002),
            2=>Duration::MAX,_=>Duration::new(next(),(next()%1000000000) as u32)}};
        let mut verdict=Verdict{cost:Cost{build_seconds:(next()%120001) as f64/1000.0},
            budget_misses:vec![BudgetMiss{unit:String::new(),observed_ms:old_cpu,
                deps_files:old_files,budget_ms,measured_ms:11,confirmation:None}]};
        /*FAILURE*/
        let decision=k::lo_gate_judge(unit_ms,unit_wall_ms,budget_ms,unit.price(),over,confirmation.is_some(),output.timed_out,build_stop.is_some(),output.success).unwrap();
        let elapsed=(verdict.cost.build_seconds*1000.0).round() as u64;
        for note in [false,true] {
            if note && confirmation.is_none(){continue;}
            let expected=if note {notes+=1;&verdict.budget_misses[0].confirmation.as_ref().unwrap().reason[..]}
                         else {failed+=usize::from(failure.is_some());failure.as_deref().unwrap_or("")};
            let activity=build_stop.unwrap_or("");
            let seconds=options.build_budget.as_secs();
            let millis=options.build_budget.subsec_millis();
            if record {
                println!("[{decision},{},{note},{unit_ms},{unit_wall_ms},{files},{old_cpu},{old_files},{seconds},{millis},{elapsed},{:?},{:?},{:?},{:?}]",
                    confirmation.is_some(),activity.as_bytes(),unit.id.as_bytes(),output.log.as_bytes(),expected.as_bytes());
                continue
            }
            let n=k::lo_gate_message(decision,confirmation.is_some(),note,unit_ms,unit_wall_ms,files as u64,
                old_cpu,old_files as u64,seconds,millis,elapsed,activity.as_bytes(),unit.id.as_bytes(),
                output.log.as_bytes(),&mut buf).unwrap();
            assert_eq!(n,expected.len() as u64,"{i}");
            assert_eq!(&buf[..n as usize],expected.as_bytes(),"{i}");
        }
    }
    if !record {println!("{count} {notes} {failed}");}
}
