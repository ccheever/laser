mod reference {
    include!("checker_body.rs");
    // The harness supplies a connected channel and delivers each reply itself.
    fn work(_:Receiver<Job>, _:Sender<(Job, Outcome)>) { unreachable!() }

    pub fn run() {
        let (tx,rx)=channel();
        let (give,results)=channel();
        let mut c=Checker{worker:Some((tx,results)),..Default::default()};
        let mut trace=vec![(1,1,1),(0,1,1),(1,1,1),(1,1,1),(1,1,2),(8,1,1),
                           (1,1,1),(6,1,2),(1,1,2),(7,1,2),(1,1,2),(1,1,1),
                           (0,1,1),(1,1,1),(0,1,1),(1,1,3),(6,1,3),(1,1,3),
                           (7,1,3),(1,1,3),(0,1,3),(1,1,3),(8,2,3)];
        for i in 3..=67 { trace.push((0,i,0)); }
        for i in 1..=66 { trace.push((7,5,i)); }
        trace.extend([(8,5,5),(7,5,5),(1,5,1),(1,5,5),(0,5,1),(1,5,65)]);
        for (op,k,p) in trace {
            let key=k.to_string();
            let j=Job{dir:PathBuf::new(),root:PathBuf::new(),key:key.clone(),print:p.to_string(),inputs:vec![],manifests:vec![]};
            let mut made=false;
            let answer=match op {
                0=>{c.made(&key);true},
                1=>c.known(&key,||{made=true;j.clone()}),
                _=>{give.send((j,if op==6{Outcome::Lost}else{Outcome::Built(op==7)})).unwrap(); c.poll(); true}
            };
            let sent=rx.try_recv().is_ok();
            let first=c.done.first().map_or("0",|x|&x.1);
            let last=c.done.last().map_or("0",|x|&x.1);
            let verdict=match c.verdicts.get(&key){None=>0,Some(Verdict::Unverified)=>1,Some(Verdict::Passed)=>2,Some(Verdict::Failed)=>3};
            println!("{op} {k} {p} {} {} {} {} {verdict} {} {} {first} {last} {} {}",
                answer as u8,made as u8,sent as u8,c.sent.is_some() as u8,
                c.verdicts.len(),c.done.len(),c.seen_failed("2") as u8,c.seen_passed(&key) as u8);
        }
    }
}
fn main(){reference::run()}
