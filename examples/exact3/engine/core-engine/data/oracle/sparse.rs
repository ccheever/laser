// Feed the original source and the actual adapter the same session responses.
// The mock on both sides uses the six relevant Verdict ordinals.
mod ce_bindings { include!("abi/data.rs"); }
impl Verdict {
    const ALL: [Verdict; 17] = {
        let mut a=[Verdict::Accepted;17];
        a[4]=Verdict::Dropped;
        a[8]=Verdict::OwnerGone;
        a[14]=Verdict::Cancelled;
        a[15]=Verdict::CommitRefused;
        a[16]=Verdict::AppRefused;
        a
    };
}
mod adapted {
    use super::*;
    // ENGINE
    mod adapter { include!("adapter.rs"); }
}
fn main(){
    let mut stock=engine::<true>();
    let mut port=adapted::engine::<true>();
    let mut steps=0;
    let mut bytes=0;
    let mut entries=0;
    let mut publish=|i:usize,ticket:u64,sequence:u64,ok:bool|{
        stock.session=Some(Session(Some(i)));
        port.session=Some(Session(Some(i)));
        let cap=Capability{record:Work(ticket)};
        let want=stock.publish_module_value(&cap,sequence,Value(ok));
        let got=port.publish_module_value(&cap,sequence,Value(ok));
        assert_eq!(got,want,"{i} {ticket} {sequence} {ok}");
        assert_eq!(port.view.status.0,stock.view.status.0);
        let mut seen=BTreeMap::new();
        for row in port.module_samples.iter().flat_map(|page|page.chunks_exact(3)){
            if row[2]!=0 {assert!(seen.insert(row[0] as usize,(row[1],row[2])).is_none());}
        }
        assert_eq!(seen,stock.module_samples);
        steps+=1;
        if i==3_000_000 && sequence==1{
            bytes=std::mem::size_of_val(port.module_samples.as_slice());
            entries=seen.len();
        }
    };
    for i in 0..10 {publish(i,i as u64,1,true);}
    publish(3_000_000,0,1,true);
    for i in [1<<32,usize::MAX,usize::MAX-1,1<<31] {
        publish(i,0,1,false);
        publish(i,0,1,true);
        publish(i,0,2,true);
        publish(i,u64::MAX,1,true);
    }
    for i in 10..145 {publish(i,0,1,true);}
    for i in (0..145).rev(){publish(i,0,2,true);}
    publish(3_000_000,0,2,true);
    assert_eq!(entries,11);
    assert_eq!(bytes,1536);
    println!("{{\"inputs\":{steps},\"entries\":{entries},\"page_bytes\":{bytes},\"pages\":{}}}",port.module_samples.len());
}
