// Use the linked runner, including error allocation and result publication.
use reference as recipe_runner;
include!("jobs.rs");

fn measure(workload: &str, arm: &str) {
    use std::hint::black_box;
    let mut inputs=Vec::new();
    harvest(|c,s,n|inputs.push((c as usize,s.to_owned(),n as usize)));
    let entries:Vec<_>=(0..50).map(|id|Entry{id,args:vec!["--target-dir".into(),"target/device".into()]}).collect();
    let execute=|e:&Entry,share|Ok(e.id+share);
    let k=arm=="k";
    let mut sum=0usize;
    let start=std::time::Instant::now();
    let expected=match workload {
        "jobs_result"=>{
            for _ in 0..20000 {
                for (cores,value,_) in black_box(&inputs) {
                    let r=if k {linked::jobs_for(*cores,value)} else {reference::jobs_for(*cores,value)};
                    sum=sum.wrapping_add(black_box(r).unwrap_or(0));
                }
            }
            inputs.iter().map(|x|x.2).sum::<usize>()*20000
        }
        "one_directory"=>{
            for _ in 0..10000 {
                let slice=black_box(&entries);
                let r=if k {linked::run(slice,8,execute)} else {reference::run(slice,8,execute)};
                sum+=black_box(r).unwrap().into_iter().sum::<usize>();
            }
            (0..50).map(|i|i+8).sum::<usize>()*10000
        }
        _=>panic!("unknown workload"),
    };
    let elapsed=start.elapsed().as_nanos();
    assert_eq!(sum,expected);
    println!("{elapsed}");
}
