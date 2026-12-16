fn main(){
    use std::panic::{catch_unwind,AssertUnwindSafe};
    let mut j=schedule::Job{exclusive:vec!["simulator".into()],..Default::default()};
    j.pools.simulator=usize::MAX;
    let mut compile=j.clone();
    compile.simulator_slots=usize::MAX;
    let jobs=[j,compile];
    let observe=|ported:bool,panic_in_record:bool|{
        let work=Work::default();
        let mut trace=Vec::new();
        let result=catch_unwind(AssertUnwindSafe(||{
            let record=|(i,a,b):(usize,f64,f64)|{
                trace.push((i,a.to_bits(),b.to_bits()));
                assert!(!panic_in_record);
            };
            if ported {integrated::simulate(&jobs,&[2.,1.],&[true],&work,record)}
            else {original::simulate(&jobs,&[2.,1.],&[true],&work,record)}
        }));
        (result.ok().map(|v|v.map(f64::to_bits)),trace,work.counts.get())
    };
    let checked=std::env::args().nth(1).unwrap()=="yes";
    let stock=observe(false,false);
    assert_eq!(stock.0.is_none(),checked);
    assert_eq!(stock.1.len(),if checked {1}else{2});
    assert_eq!(stock,observe(true,false));
    assert_eq!(observe(false,true),observe(true,true));
    // Include compilation-alone, real-row duration and priority. Every
    // callback timestamp and final result is compared as raw bits.
    let values=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::from_bits(0x7ff8000000000042),
                f64::from_bits(1),1.0];
    let mut cases=0;
    for x in values {for y in values {
        let jobs=[schedule::Job{seconds:x,..Default::default()},schedule::Job::default()];
        let sample=|ported:bool|{
            let mut trace=Vec::new();
            let work=Work::default();
            let record=|(i,a,b):(usize,f64,f64)|trace.push((i,a.to_bits(),b.to_bits()));
            let result=if ported {integrated::simulate(&jobs,&[x,y],&[true],&work,record)}
                else {original::simulate(&jobs,&[x,y],&[true],&work,record)};
            (result.map(f64::to_bits),trace,work.counts.get())
        };
        assert_eq!(sample(false),sample(true),"{x:?} {y:?}");
        cases+=1;
    }}
    println!("MATRIX {} {} {cases}",cfg!(debug_assertions),checked);
}
