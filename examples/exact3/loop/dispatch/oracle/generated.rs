// Appended in a disposable oracle crate. Every reference method and the
// two delimited pieces of record_run are read from the exact pin.
use crate::hourly::*;
use crate::units::{Units, Unit, Platform, Awaited};
use std::collections::BTreeMap;
mod binding { include!("dispatch.rs"); }
use binding::ffi::*;
include!("catalog.rs");
fn hit(_: &str) {}
include!("record.rs");
include!("selection_cases.rs");
include!("allowance_cases.rs");

fn original(units:&Units, commands:Vec<Command>, interrupted:bool, subset:Option<Subset>) -> Record {
    let (workers,test_threads,selection_tier)=(1,1,Tier::All);
    let (makespan_seconds,processor_class)=(0.0,ProcessorClass::Uncalibrated);
    let (revision,tree,load_before,load_after)=(String::new(),String::new(),String::new(),String::new());
    let provisional_apple_traces=vec![];
    // ORIGINAL_RECORD
    record
}

fn sample(seed:&mut u64)->u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed>>16
}

fn floating(i:usize,x:u64)->f64 {
    match i%32 {
        0=>-0.0,1=>0.0,2=>f64::INFINITY,3=>f64::NEG_INFINITY,4=>f64::NAN,
        5=>f64::from_bits(1),6=>f64::from_bits(0x8000000000000001),
        _=>(x%2000000000) as f64/100000.0,
    }
}

fn check_record(i:usize,x:u64,units:&mut Units) {
    let n=(x%6) as usize;
    let subset=x&64!=0;
    let interrupted=x&128!=0;
    let mut commands=vec![];
    let tier=Tier::EVERY[(i/7)%3];
    for j in 0..n {
        let mut c=Command::default();
        c.command=format!("{j}");
        let k=((x>>(j*5))%8) as usize;
        c.status=["not_started","failed","timed-out","passed","awaited","interrupted","skipped","unknown"][k].into();
        if x&(1<<(j+9))!=0 { c.refused_by=Some(["z","","a","ā","a-"][(x as usize>>j)%5].into()); }
        if j<4 { c.units.push(units.units[j].id.clone()); }
        if x&(1<<(j+20))!=0 { c.units.push(units.units[0].id.clone()); }
        c.seconds=floating(i+j,x);
        c.processor_seconds=floating(i+7+j,x^100);
        if k==2 {c.timeout=Some(Timeout{phase:Phase::Run,deadline_seconds:0.0,elapsed_seconds:1.0});}
        #[cfg(debug_assertions)]
        {
            c.dispatch_work.scheduler_visits=x;
            c.dispatch_work.artifact_runs=j as u64;
            c.dispatch_work.shared_builds=x/7;
        }
        commands.push(c);
    }
    let (covered,tags)=associate(units,&commands,tier,subset);
    for (k,u) in units.units.iter().enumerate() {
        assert_eq!(covered[k]!=0,commands.iter().any(|c|c.units.contains(&u.id))||!subset && tier.runs(Some(u)),"coverage {i} {x} {k}");
    }
    for (k,c) in commands.iter().enumerate() {
        let expected=unit_for(units,c).map(|u|&u.id);
        assert_eq!(units.units.get(tags[3*k+2] as usize).map(|u|&u.id),expected,"unit {i} {x}");
    }
    let (got,pending,reds,pubs)=totals(&commands,&tags,interrupted,subset);
    #[cfg(debug_assertions)]
    let work=charges(&commands);
    let want=original(units,commands,interrupted,subset.then(||Subset{flags:vec![],units:vec![]}));
    let header=[want.passed as u64,["complete","subset","interrupted"].iter().position(|s|*s==want.status).unwrap() as u64,
        want.passed_count as u64,want.failed_count as u64,want.skipped_count as u64,want.refused_count as u64,
        want.not_started.len() as u64,want.awaited_count as u64,want.refused_by_publisher.len() as u64,
        want.commands.iter().filter(|c|c.timeout.is_some()).count() as u64,want.processor_seconds.to_bits(),want.quiet_seconds.to_bits()];
    assert_eq!(got,header,"record {i} {x}");
    assert!(pending.iter().map(|&k|&want.commands[k as usize].command).eq(want.not_started.iter()),"pending {i} {x}");
    assert!(reds.iter().map(|&k|(&want.commands[k as usize].command,&units.units[tags[k as usize*3] as usize].awaited.as_ref().unwrap().reason))
        .eq(want.awaited.iter().map(|a|(&a.command,&a.awaited.reason))),"awaited {i} {x}");
    assert!(pubs.chunks_exact(2).map(|p|(want.commands[p[0] as usize].refused_by.as_ref().unwrap(),p[1] as usize))
        .eq(want.refused_by_publisher.iter().map(|(k,&v)|(k,v))),"publishers {i} {x}");
    #[cfg(debug_assertions)]
    assert_eq!((work.scheduler_visits,work.artifact_runs,work.shared_builds),
        (want.dispatch_work.scheduler_visits,want.dispatch_work.artifact_runs,want.dispatch_work.shared_builds),"charges {i} {x}");
}

#[test]
fn lo_dispatch_generated() {
    let iterations:usize=std::env::var("LO_CASE_COUNT").unwrap().parse().unwrap();
    let repo=crate::tests::Repo::new();
    repo.write_units(include_str!("dispatch_rows.txt"));
    let mut units=Units::load(repo.directory.path(),None).unwrap();
    units.units.truncate(4);
    assert_eq!(units.units.len(),4);
    for (k,u) in units.units.iter_mut().enumerate(){
        u.quiet=k%2==0;
        u.daily=k>=2;
        u.awaited=(k%3!=1).then(||Awaited{reason:k.to_string(),until:"event".into(),diagnostic:None});
    }
    for u in &mut units.units { u.prebuilt.clear(); u.publishes=None; }
    units.units[0].publishes=Some("cache".into());
    units.units[1].prebuilt.push("cache".into());
    let mut seed=0x9ed1884b;
    let mut completed=0;
    for i in 0..iterations {
        let x=sample(&mut seed);
        check_record(i,x,&mut units);
        let line=match i%512 {
            0=>"é".repeat(7999),1=>"\u{10000}".repeat(8000),2=>"a".repeat(8001),
            _=>format!("{x}\r\n\0δ🦀{:?}",char::from_u32((x%0x110000) as u32))
        };
        let end=line.char_indices().nth(8000).map_or(line.len(),|p|p.0);
        assert_eq!(lo_dispatch_log_end(line.as_bytes()).unwrap() as usize,end,"log {i} {x}");
        let sep=[" ","\n","\t","\r\n","\u{00a0}","\u{2003}","\u{0085}","\u{2028}","\u{200b}","\0",""][i%11];
        let fast=x as u32;
        let total=(x>>11) as u32;
        let counts=match i%7 {
            0=>format!("+{fast}{sep}{total}"),1=>format!("{fast}{sep}{total} {i}"),
            2=>format!(" {fast}{sep}{total} "),3=>format!("0{fast}{sep}+{total}"),
            4=>format!("{x}{sep}{total}"),5=>format!("-{fast}{sep}{total}"),
            _=>format!("{fast}{sep}{total}"),
        };
        assert_eq!(lo_dispatch_processor(counts.as_bytes()).unwrap(),ProcessorClass::from_counts(&counts) as u32,"processor {i} {counts:?}");
        let reason=format!("{}{line}",["","interrupted","missing requirements:","budget-exceeded:","interrupte","missing requirements","budget-exceeded"][i%7]);
        let mut row=Command::default();
        let interrupted=record_error(&mut row,reason.clone());
        let tag=lo_dispatch_error(reason.as_bytes(),false).unwrap();
        assert_eq!(row.status,["not_started","passed","failed","timed-out","skipped","interrupted"][tag as usize],"reason {i} {reason:?}");
        assert_eq!(interrupted,tag==5);
        assert_eq!(lo_dispatch_error(reason.as_bytes(),true).unwrap()==3,matches!(PhaseError::from(reason.as_str()),PhaseError::TimedOut(..)));
        if i<256 {
            let bytes=[i as u8,0xff];
            assert!(std::str::from_utf8(&bytes).is_err());
            assert_eq!(lo_dispatch_processor(&bytes).unwrap(),ProcessorClass::Uncalibrated as u32);
            assert_eq!(lo_dispatch_log_end(&bytes).unwrap(),u32::MAX);
        }
        selection_case(i,x,&units);
        allowance_case(i,x);
        completed+=1;
    }
    println!("DISPATCH_GENERATED {completed} {seed}");
}
