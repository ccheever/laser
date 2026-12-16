use exact_core_regions::template::{address, occurrences};
use std::{hint::black_box, time::Instant};
include!(env!("REGIONS_BINDING"));
#[link(name = "regions", kind = "static")]
unsafe extern "C" {}

fn sample(mode: usize) -> (u128, usize) {
    let now = Instant::now();
    let mut sum = 0;
    for _ in 0..100_000 {
        let p = black_box("/0:3:n:7/1");
        let k = black_box("s:a key of more than nine bytes");
        let s = if mode == 3 {
            let mut dst = vec![0; p.len() + k.len() + 6];
            let len = ffi::cr_address(p.as_bytes(), k.as_bytes(), &mut dst).unwrap();
            assert!(len <= dst.len() as u64);
            dst.truncate(len as usize);
            String::from_utf8(dst).unwrap()
        } else {
            if mode == 2 {
                std::str::from_utf8(black_box(p.as_bytes())).unwrap();
                std::str::from_utf8(black_box(k.as_bytes())).unwrap();
            }
            address(p, k)
        };
        if mode == 3 {
            let mut cursor = 0;
            loop {
                let span = ffi::cr_next(s.as_bytes(), cursor).unwrap();
                if span == 0 {
                    break;
                }
                cursor = u32::try_from(span & 0xffff_ffff).unwrap();
                sum += black_box(&s[(span >> 32) as usize..cursor as usize]).len()
            }
        } else {
            if mode == 2 {
                std::str::from_utf8(black_box(s.as_bytes())).unwrap();
            }
            for item in occurrences(&s) {
                sum += black_box(item).len()
            }
        }
        sum += black_box(s.capacity());
    }
    (now.elapsed().as_nanos(), sum)
}
mod scaling { include!("harvest/scaling.rs"); }
// The adapter's read replay, included unchanged so the bench times the
// same paging and merge the unchanged suites run through.
mod regions_k { pub use super::ffi; }
#[allow(dead_code)]
mod reads {
    use std::collections::BTreeSet;
    use super::regions_k;
    include!(concat!(env!("REGIONS_ADAPTER"), "/reads.rs"));
    pub fn replay(cells: &mut BTreeSet<usize>, mine: &[u64]) { replay_reads(cells, mine) }
    pub fn ids(cells: &BTreeSet<usize>) -> Vec<u64> { cell_ids(cells) }
}
fn main() {
    println!("round,rust_ns,noise_ns,checked_ns,k_ns,sum");
    for i in 0..17 {
        let mut row = [0; 4];
        let mut sums = [0; 4];
        for j in 0..4 {
            let m = if i % 2 == 0 { j } else { 3 - j };
            (row[m], sums[m]) = sample(m);
        }
        assert!(sums.iter().all(|x| *x == sums[0]));
        if i >= 2 {
            println!(
                "{},{},{},{},{},{}",
                i - 1,
                row[0],
                row[1],
                row[2],
                row[3],
                sums[0]
            )
        }
    }
    scaling::run(true);
    storage_samples();
}

mod schedule { include!("harvest/schedule.rs"); }
mod debit { include!("harvest/debit.rs"); }

// The lowerer is an ordinal producer in both arms. Force materialization
// of the two representations and consume every body in grouped order.
fn programs(p:&exact_plan::Plan, k:bool) -> u64 {
    let mut hash=0u64;
    let mut observe=|arm:usize,slot:u32,body:u32| {
        hash=hash.wrapping_mul(65537) ^ ((arm as u64)<<48 | (slot as u64)<<24 | body as u64);
    };
    if k {
        let owners:Vec<_>=p.slots.iter().map(|s|s.owner.map_or(u32::MAX,|a|a.0)).collect();
        let nodes:Vec<_>=p.nodes.iter().map(|n|ffi::CrArmedNode{
            arm:n.arm.map_or(u32::MAX,|a|a.0),handlers:n.handlers.len
        }).collect();
        let mut spans=vec![0;p.arms.len()];
        let mut lower=vec![0;owners.len()];
        let mut order=vec![0;owners.len()];
        let reply=ffi::cr_schedule(&owners,&nodes,&mut spans,&mut lower,&mut order).unwrap();
        assert_eq!(reply>>32,1);
        let mut bodies=Vec::with_capacity(reply as u32 as usize);
        for &id in &lower[..reply as u32 as usize] {
            let _=p.code(p.slot(exact_plan::SlotsId(id)).init);
            bodies.push((id,bodies.len() as u32));
        }
        for (arm,&span) in spans.iter().enumerate() {
            for &i in &order[span as u32 as usize..(span>>32) as usize] {
                let (slot,body)=bodies[i as usize];
                observe(arm,slot,body);
            }
        }
    } else {
        let (groups,stateful)=schedule::reference(p).unwrap();
        assert!(stateful);
        for (arm,group) in groups.iter().enumerate() {
            for &(slot,body) in group {observe(arm,slot.0,body)}
        }
    }
    hash
}

fn slots(k:bool) -> u64 {
    use std::collections::BTreeMap;
    let mut sum=0;
    let result:BTreeMap<u32,u64>=if k {
        let mut ids=Vec::new();
        let mut values=Vec::new();
        for i in 0..256 {
            ids.push(0);
            assert!(ffi::cr_stage(&mut ids,i,i*2).unwrap());
            values.push(u64::from(i));
            let at=ffi::cr_locate(&ids,i).unwrap();
            if at!=0 {sum+=values[at as usize-1]}
        }
        ids.into_iter().zip(values).collect()
    } else {
        let mut slots=BTreeMap::new();
        for i in 0..256 {
            slots.insert(i*2,u64::from(i));
            if let Some(&v)=slots.get(&i) {sum+=v}
        }
        slots
    };
    sum+black_box(result).values().sum::<u64>()
}

fn props(k:bool) -> u64 {
    // Value handles are u32. Both arms acquire the same BTreeSet from
    // the evaluator. Include saved read storage and four probes per row.
    use std::collections::BTreeSet;
    let mut sum=0;
    if k {
        let mut rows=vec![ffi::CrProperty::default();64];
        let mut payloads=Vec::new();
        for i in 0..64u32 {
            let reads:BTreeSet<_>=(0..8).map(|j|i as usize+j).collect();
            let ids:Vec<_>=reads.iter().map(|&id|id as u64).collect();
            let mut saved=vec![0;ids.len()];
            assert!(ffi::cr_freeze(&mut rows[i as usize],i,&ids,&mut saved).unwrap());
            payloads.push((i,saved));
        }
        for j in 0..256 {
            let token=ffi::cr_cached(&rows,5,5+(j*13)%64).unwrap();
            let (v,cells)=&payloads[token as u32 as usize-1];
            sum+=u64::from(*v)+cells[..(token>>32) as usize].iter().sum::<u64>();
        }
    } else {
        let mut rows=vec![None;64];
        for i in 0..64u32 {
            let reads:BTreeSet<_>=(0..8).map(|j|i as usize+j).collect();
            rows[i as usize]=Some((i,reads));
        }
        for j in 0..256 {
            let (v,cells)=rows[(j*13)%64].as_ref().unwrap();
            sum+=u64::from(*v)+cells.iter().sum::<usize>() as u64;
        }
    }
    sum
}

// A child's reads rejoin its caller's set. Shipping Rust swaps the sets
// and extends; the adapter projects both and merges in K by pages.
fn merged(k:bool,prior:&std::collections::BTreeSet<usize>,child:&std::collections::BTreeSet<usize>)->u64 {
    let mut cells=child.clone();
    if k {
        let mine=std::mem::replace(&mut cells,prior.clone());
        reads::replay(&mut cells,&reads::ids(&mine));
    } else {
        let mine=std::mem::replace(&mut cells,prior.clone());
        cells.extend(&mine);
    }
    let cells=black_box(cells);
    cells.iter().map(|&id|id as u64).sum::<u64>()+cells.len() as u64
}

fn charges(k:bool)->u64 {
    let mut spent=0;
    let mut sum=0;
    let mut state=ffi::CrGateWalk::default();
    for i in 0..1024 {
        let bytes=black_box(i&127);
        let (outer,hook)=(i%3==0,i%5!=0);
        let op=if k {
            let op=ffi::cr_debit(&mut state,bytes as u64,outer,hook).unwrap();
            spent=state.charged as usize;
            op
        } else {
            let (total,op)=debit::reference(spent,bytes,outer,hook);
            spent=total;
            op
        };
        sum+=u64::from(op)
    }
    sum+spent as u64
}

fn storage_samples() {
    use exact_plan::*;
    let mut p=Plan::default();
    p.arms=(0..128).map(|_|ArmsRow{region:RegionsId(0)}).collect();
    for i in 0..4096 {
        p.slots.push(SlotsRow{name:StrId(0),ty:TypesId(0),init:Code::default(),
            owner:(i%5!=0).then_some(ArmsId(i*17%128)),late:false,persist:false});
    }
    let small:(std::collections::BTreeSet<usize>,std::collections::BTreeSet<usize>)=
        ((0..64).map(|i|i*3).collect(),(0..32).map(|i|i*5).collect());
    let large:(std::collections::BTreeSet<usize>,std::collections::BTreeSet<usize>)=
        ((0..100_000).map(|i|i*2).collect(),(0..100_000).map(|i|i*3).collect());
    println!("workload,round,rust_ns,k_ns,checksum");
    for (name,repeats) in [("schedule",20),("slots",40),("properties",40),("debits",80),("reads",400),("paged_reads",2)] {
        for i in 0..17 {
            let mut samples=[(0,0);2];
            for j in 0..2 {
                let m=(i+j)%2;
                let k=m==1;
                let start=Instant::now();
                let mut result=0u64;
                for _ in 0..repeats {
                    let n=match name {
                        "schedule"=>programs(black_box(&p),k),
                        "slots"=>slots(k),
                        "properties"=>props(k),
                        "reads"=>merged(k,black_box(&small.0),black_box(&small.1)),
                        "paged_reads"=>merged(k,black_box(&large.0),black_box(&large.1)),
                        _=>charges(k),
                    };
                    result=result.wrapping_add(black_box(n));
                }
                samples[m]=(start.elapsed().as_nanos()/repeats,result);
            }
            assert_eq!(samples[0].1,samples[1].1);
            if i>=2 {println!("{name},{},{},{},{}",i-1,samples[0].0,samples[1].0,samples[0].1)}
        }
    }
}
