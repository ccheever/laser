// The selected test-support functions are copied verbatim beside this
// file. Plain carriers keep the test independent of the live engine.
use serde_json::{json,Value as Json};
include!("selected.rs");
fn main(){
    for status in [0,1,2,3,200,201,204,290,291,292,293,294,295,296,297,298,299,65535] {
        for list in [false,true] {
            for ticket in [0,u64::MAX] {
                println!("reply\t{status}\t{}\t{ticket}\t{}",list as u8,reply(status,list,ticket));
            }
        }
    }
    let base=Scenario{name:String::new(),mode:"queue".into(),count:1,sends:1,trap:false,reverse:false,
        outcomes:[200;2],assign:false,deferred:false,gap:false,refresh:0,input:0,hide:false,bound:0,
        separate:false,continuation:false,automatic:false,case:String::new()};
    let mut rows=vec![base.clone()];
    for i in 0..16 {
        let mut s=base.clone();
        match i{
            0=>s.count=2,1=>s.sends=2,2=>s.trap=true,3=>s.reverse=true,4=>s.outcomes[0]=201,5=>s.outcomes[1]=199,
            6=>s.assign=true,7=>s.deferred=true,8=>s.gap=true,9=>s.refresh=1,10=>s.input=1,11=>s.hide=true,
            12=>s.bound=1,13=>s.separate=true,14=>s.continuation=true,_=>s.automatic=true,
        }
        rows.push(s);
    }
    for mode in ["queue","parallel","parallel-1"] {
        for bound in [64,65,66] {
            for separate in [false,true] {
                rows.push(Scenario{mode:mode.into(),bound,hide:true,separate,..base.clone()});
            }
        }
    }
    for name in ["then-state","then-state0","queue-batch","refresh-recovery","equal-depth-0","equal-depth-1","equal-depth-3"]{
        for automatic in [false,true] {rows.push(Scenario{case:name.into(),automatic,..base.clone()});}
    }
    for s in rows {
        let v=[s.count,s.sends,s.trap as usize,s.reverse as usize,s.outcomes[0] as usize,s.outcomes[1] as usize,
            s.assign as usize,s.deferred as usize,s.gap as usize,s.refresh as usize,s.input as usize,s.hide as usize,
            s.bound,s.separate as usize,s.continuation as usize,s.automatic as usize];
        println!("blocking\t{}\t{}\t{v:?}\t{}",s.mode,s.case,blocking(&s) as i64);
    }
}
