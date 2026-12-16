// Compile the original expressions with small projections of their inputs.
// The Rust test target exercises the full types as well.
#![allow(dead_code,unused_assignments,unused_variables)]
use std::{collections::HashSet, path::PathBuf, time::Duration, panic::{catch_unwind,AssertUnwindSafe}};
#[path="abi/gate.rs"] mod k;
#[derive(Default)]
struct Verdict {
    cost: Cost, failures: Vec<UnitName>, passed_units: Vec<UnitName>,
    not_started: Vec<UnitName>, hourly: Vec<UnitName>, skipped: Vec<UnitName>,
}
#[derive(Default)]
struct Cost { test_seconds:f64 }
struct UnitName { unit:String }
struct Unit { id:String, check:usize }
struct Units { units:Vec<Unit> }
struct Selection { gate:Vec<usize>, hourly:Vec<(usize,())> }
fn finding(unit:&Unit, _:String)->usize { unit.check }
impl Unit {
    fn price(&self)->u64 { 1 }
    /*HARD*/
}

fn unreported(names:&[&str], selected:&[&str])->Vec<usize>{
    let mut verdict=Verdict::default();
    for (i,name) in names.iter().enumerate(){
        let list=match i%5 {0=>&mut verdict.passed_units,1=>&mut verdict.failures,2=>&mut verdict.not_started,3=>&mut verdict.hourly,_=>&mut verdict.skipped};
        list.push(UnitName{unit:name.to_string()});
    }
    let units=Units{units:selected.iter().enumerate().map(|(check,s)|Unit{id:s.to_string(),check}).collect()};
    let half=selected.len()/2;
    let selection=Selection{gate:(0..half).collect(),hourly:(half..selected.len()).map(|i|(i,())).collect()};
    let reason="stop";
    /*REPORTED*/
    unreported
}

fn remove(mut records:Vec<(std::time::SystemTime,PathBuf)>)->Vec<PathBuf>{
    const LIMIT:usize=8;
    let mut paths=vec![];
    /*REMOVE*/
        paths.push(path.clone());
    }
    paths
}

struct Budget(f64);
impl Budget { fn as_secs_f64(&self)->f64 { self.0 } }
struct Output { elapsed_ms:u64, cpu_ms:u64, success:bool, timed_out:bool }

fn charge(mut a:[u64;7], elapsed:u64, cpu:u64, bits:u64, f:u32)->([u64;7],bool){
    let building=f&1!=0;
    let last=f&2!=0;
    let mut verdict=Verdict::default();
    let mut phase=f64::from_bits(a[0]);
    verdict.cost.test_seconds=phase;
    let mut output=Output{elapsed_ms:elapsed,cpu_ms:cpu,success:f&4!=0,timed_out:f&8!=0};
    let budget=Budget(f64::from_bits(bits));
    let allowance=if f&16!=0 {Duration::ZERO} else {Duration::MAX};
    let unit=Unit{id:String::new(),check:0};
    let mut estimated_waiting_ms=a[1];
    let mut prerequisite_steps_ms=a[2];
    let mut unit_ms=a[3];
    let mut unit_wall_ms=a[4];
    let mut build_stop=None;
    let ok=catch_unwind(AssertUnwindSafe(||{
        let charged=if building {&mut phase} else {&mut verdict.cost.test_seconds};
        /*CHARGE*/
    })).is_ok();
    a[0]=if building {phase} else {verdict.cost.test_seconds}.to_bits();
    a[1..5].copy_from_slice(&[estimated_waiting_ms,prerequisite_steps_ms,unit_ms,unit_wall_ms]);
    if ok {a[5]=output.timed_out as u64;a[6]=output.success as u64;}
    (a,ok)
}

fn main(){
    std::panic::set_hook(Box::new(|info| {
        if !info.to_string().contains("attempt to add with overflow"){ eprintln!("{info}"); }
    }));
    let count=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let record=std::env::args().nth(2).is_some();
    let checked=catch_unwind(||std::hint::black_box(u64::MAX)+1).is_err();
    let mut seed=816713827348_u64;
    let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);seed};
    let special=[0,1u64<<63,f64::INFINITY.to_bits(),f64::NEG_INFINITY.to_bits(),f64::NAN.to_bits(),1,0xfff8000000001234,0x7ff0000000001234,1f64.to_bits()];
    let mut panics=0;
    for i in 0..count {
        let mut a=[next(),next()%100,next()%100,next()%100,next()%150000,8,9];
        let mut bits=next();
        if i%3==0 {a[0]=special[(i/3)%special.len()];bits=special[(i/27)%special.len()];}
        let mut elapsed=next()%150000;
        let mut cpu=next()%100000;
        let mut f=next() as u32;
        if i%67==0 {elapsed=next();cpu=next();}
        if i%101==0 {
            let slot=1+(i/101)%4;
            a[slot]=u64::MAX;
            elapsed=5;cpu=3;f=if slot==2 {1} else {0};
        }
        let (expected,ok)=charge(a,elapsed,cpu,bits,f);
        if record {
            if i<12 { println!("[0,{a:?},{elapsed},{cpu},{bits},{f},{expected:?}]"); }
            continue
        }
        let status=k::lo_gate_debit(&mut a,elapsed,cpu,bits,f&1!=0,f&2!=0,f&4!=0,f&8!=0,f&16!=0 && elapsed>0,checked).unwrap();
        assert_ne!(status,0);
        assert_eq!(ok,status==5,"{i}");
        assert_eq!(expected,a,"{i}");
        panics+=usize::from(!ok);
    }
    if !record {assert_eq!(panics>0,checked);}
    if checked { println!("debit {count} checked {panics}");return; }
    let pool=["x","λ","xy","", "a", "aa","b","B","z","🦀","5","xx","\0"];
    for i in 0..count {
        let mut text=String::new();
        let mut span=|s:&str| {let n=text.len();text.push_str(s);((n as u64)<<32)|s.len() as u64};
        let mut pick=||pool[next() as usize%pool.len()];
        let names:Vec<_>=(0..i%13).map(|_|pick()).collect();
        let selected:Vec<_>=(0..i%11).map(|_|pick()).collect();
        let have:Vec<_>=names.iter().map(|s|span(s)).collect();
        let want:Vec<_>=selected.iter().map(|s|span(s)).collect();
        let mut dst=[0;21];
        let missing=unreported(&names,&selected);
        if record {
            println!("[1,{:?},{have:?},{want:?},{missing:?}]",text.as_bytes());
        } else {
        let n=k::lo_gate_unreported(text.as_bytes(),&have,&want,&mut dst).unwrap() as usize;
        assert_eq!(missing,dst[..n].iter().map(|&i|i as usize).collect::<Vec<_>>());
        }
        let mut files=vec![];
        let mut paths=vec![];
        let mut records=vec![];
        for j in 0..i%20 {
            let s=(next()%5) as i64-2;
            let ns=next()%3;
            let stamp=std::time::UNIX_EPOCH+Duration::from_secs((s+2) as u64)-Duration::from_secs(2)+Duration::from_nanos(ns);
            let path=format!("gate-{}-{j}.json",pool[next() as usize%pool.len()]);
            files.extend([s as u64,ns,((text.len() as u64)<<32)|path.len() as u64]);
            text.push_str(&path);
            records.push((stamp,PathBuf::from(&path)));
            paths.push(PathBuf::from(path));
        }
        if record {
            let indices:Vec<_>=remove(records).iter().map(|p|paths.iter().position(|q|q==p).unwrap()).collect();
            println!("[2,{:?},{files:?},{indices:?}]",text.as_bytes());
            continue
        }
        let n=k::lo_gate_remove(text.as_bytes(),&files,&mut dst).unwrap() as usize;
        assert_eq!(remove(records),dst[..n].iter().map(|&i|paths[i as usize].clone()).collect::<Vec<_>>());
    }
    if record {return;}
    println!("debit {count} wrapping {panics} unreported {count} remove {count}");
}
