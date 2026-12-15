include!(concat!(env!("S"),"/profile.rs"));
pub fn cases(){
    for amount in [0u128,51,1<<64,(1<<65)-15]{
        for solve in [false,true]{
            let mut p=Profile::default();
            for sub in (0..4).rev(){
                p.record(Instant(amount),"velocity",sub,0,11);
                p.relax(Instant(72),33,sub,[if !solve && amount==51{10}else{11},11],solve);
            }
            p.record(Instant(100),"a",1,3,2);
            p.record(Instant(104),"a",1,3,3);
            p.narrow(Instant(19),4,2,3);
            p.narrow(Instant(29),2,4,2);
            p.contact(2,1);
            p.contact(1,1);
            let check=|manifolds,points,coordinates|{
                let Err(error)=std::panic::catch_unwind(||p.check_pile(manifolds,points,coordinates)) else{return 0};
                let msg=error.downcast_ref::<String>().unwrap();
                for (name,code) in [("velocity",3),("refresh",4),("relax",5)]{
                    if msg.contains(&format!("{name} pass 0 must account for every coordinate")){return code}
                }
                if msg.contains("left: 2"){return 1}
                if msg.contains("left: 3"){return 2}
                panic!("unexpected rejection {msg}");
            };
            let (normal,count,points,work)=(check(2,3,11),check(1,4,2),check(2,4,2),check(2,3,2));
            let t=p.stages.values().chain(p.pairs.iter().flatten()).map(|r|r.ns).sum::<u128>();
            let a=p.stages[&("a",1,3)];
            let b=p.pairs[2][4];
            println!("pc_profile_test(low: {}, high: {}, solve: {solve}, normal: {normal}, count_error: {count}, points_error: {points}, work_error: {work}, n: {}, calls: {}, work: {}, pair: {}, solved: {}, supports: {}, patches: {}, lo: {}, hi: {})",
                amount as u64,amount>>64,p.stages.len(),a.calls,a.work,b.work,p.solved[2],p.supported[1],p.patches[3],t as u64,t>>64);
        }
    }
}
