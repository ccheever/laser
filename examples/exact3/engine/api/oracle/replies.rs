use super::*;
use reply_authority::ReplyEpoch;
use std::{collections::HashSet, env, process::Command};

fn generation() -> u64 {
    let salt = u64::from_ne_bytes(std::hash::BuildHasher::hash_one(
        &std::hash::RandomState::new(), std::process::id()).to_ne_bytes());
    k::ea_generation(0, salt).unwrap()
}

pub fn check() {
    let mut distinct = HashSet::new();
    for j in 0..10000 {
        let g = k::ea_generation(j, 77).unwrap();
        let rust = ReplyEpoch::default().issue_for_owner(7,1,1).0.generation;
        for value in [g, rust] {
            assert!(((1<<52)..(1<<53)).contains(&value));
            assert_eq!(value as f64 as u64, value);
        }
        assert!(distinct.insert(g));
    }
    assert!(!distinct.insert(k::ea_generation(0, 77).unwrap()));
    for _ in 0..2 {
        let child = Command::new(env::current_exe().unwrap()).arg("generation").output().unwrap();
        assert!(child.status.success());
        assert!(distinct.insert(std::str::from_utf8(&child.stdout).unwrap().trim().parse().unwrap()));
    }
    let mut count = 0;
    for n in [8,64] {
        for faults in 0..64 {
            for kind in 0..=2 {
                for durable in [false, true] {
                    for status in [Verdict::Queued,Verdict::Consumed,Verdict::Cancelled,Verdict::UnknownCapability] {
                        let mut epoch = ReplyEpoch::default();
                        let (mut info,mut stamp) = epoch.issue_for_owner(7,n, n);
                        info.kind = [Kind::OneShot, Kind::Subscription, Kind::Durable(Recovery::Unknown)][kind as usize];
                        if faults&1!=0 {info.session+=1}
                        if faults&2!=0 {info.generation+=1}
                        if faults&4!=0 {stamp=ReplyEpoch::default().issue_for_owner(7,n,n).1}
                        if faults&8!=0 {info.owner+=1}
                        if faults&16!=0 {info.ticket=0}
                        if faults&32!=0 {epoch.rotate()}
                        let mut reads = 0;
                        let issued = |ticket| {
                            reads+=1;
                            (ticket!=0).then_some((ticket,status))
                        };
                        let v = if durable {epoch.admit_durable(7,&info,&stamp,issued)}
                            else {epoch.admit(7,&info,&stamp,issued)};
                        assert_eq!(k::ea_admission_probe(n as u32,faults,kind,status as u32,durable).unwrap(),
                            v as u32+(reads<<8));
                        count+=1;
                    }
                }
            }
        }
    }
    println!("{count} admission verdicts and access counts matched, {} distinct generations",distinct.len());
}

pub fn child() -> bool {
    if env::args().nth(1).as_deref() == Some("generation") {
        println!("{}", generation());
        return true
    }
    false
}
