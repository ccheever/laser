use std::hint::black_box;
use std::time::Instant;
fn main() {
    let flags:Vec<_>=(0..256u32).filter(|f|f&3!=3).collect();
    let jobs:Vec<_>=flags.iter().map(|&f|input(f)).collect();
    let names=["","commit","rollback","removal","revalidation","turn","layout","batch of writes"];
    let mut times=[0u128;2];
    for pair in 0..11 {
        let mut checks=[0usize;2];
        for turn in 0..2 {
            let arm=(pair+turn)%2;
            let start=Instant::now();
            for _ in 0..2000 {
                if arm==0 {
                    for job in &jobs {checks[arm]+=black_box(job).unfinished().unwrap_or("").len();}
                } else {
                    for &f in &flags {checks[arm]+=names[observe_k::la_layout_job_unfinished(black_box(f)).unwrap() as usize].len();}
                }
            }
            times[arm]=start.elapsed().as_nanos();
        }
        assert_eq!(checks[0],checks[1]);
        println!("{pair},{},{},{},{},{}",times[0],times[1],checks[0],jobs.len()*size_of::<LayoutJob<()>>(),flags.len()*4);
    }
}
