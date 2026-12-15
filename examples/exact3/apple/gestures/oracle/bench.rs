use gestures::AppleGestureSession;
use exact_motion::gesture::{PointerPhase::*,PointerSample};
use std::{hint::black_box,time::Instant};

fn main(){
    let n=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let mut sum=0u64;
    let start=Instant::now();
    for _ in 0..n{
        let mut a=AppleGestureSession::new();
        let node=black_box(10);
        let ids=a.register_dsl(node,black_box("detents(translate, 0, 300, 600, resistance=0.2, scroll=yield)")).unwrap();
        assert_eq!(ids.len(),1);
        for (phase,y,t) in [(Down,0.,0.),(Move,10.,0.01),(Move,320.,0.05),(Up,320.,0.08)]{
            let hits:&[u64]=if phase==Down{&[node]}else{&[]};
            sum+=a.step_pointer(PointerSample::new(1,phase,50.,y,t),hits).unwrap() as u64;
        }
        let cues=a.take_haptics();
        let commits=a.take_commits();
        assert_eq!((cues.len(),commits.len()),(1,1));
        sum+=black_box(cues[0].node)+black_box(commits[0].wire_id()) as u64;
    }
    assert_eq!(sum,27*n);
    println!("{} {}",start.elapsed().as_nanos(),sum);
}
