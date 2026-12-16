// Warm per-view name lookup. The pinned tables and both controls
// receive identical string bytes, hits and misses. No command sink.
#![allow(dead_code,unused_imports)]
use exact_game_core::data::{KeyMap,OrderedMap};
use std::{hint::black_box,mem::size_of,time::Instant};
mod k {include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs"));}
type Stock=KeyMap<u32,OrderedMap<&'static str,u64>>;
const KEYS:[&str;9]=["a","alpha","b","before","bloom","depth","scene","view","zz"];
fn run<const ARM:usize>()->(u128,u64){
    let mut stock=Stock::new();
    let mut t=k::rc_index_new().unwrap();
    let mut nodes=vec![0u64;6*64];
    let mut values=Vec::new();
    for view in 0u32..64{
        let mut prior=OrderedMap::new();
        let mut sorted=Vec::new();
        for (i,key) in KEYS[..8].iter().copied().enumerate(){
            let value=u64::from(view)<<32 | (i as u64+1);
            prior.insert(key,value);
            sorted.push((key,value));
        }
        stock.set(view,prior);
        t=k::rc_device_slot(&t,&mut nodes,u64::from(view),true).unwrap();
        assert_eq!(t.code,0);
        assert_eq!(t.old,values.len() as u64);
        values.push(sorted);
    }
    let mut digest=0u64;
    let start=Instant::now();
    for i in 0u32..131072{
        let view=black_box(i.wrapping_mul(37)%65);
        let name=black_box(KEYS[i as usize%9]);
        let hit=if ARM==0{
            stock.get(view).and_then(|targets|targets.get(&name)).copied()
        }else{
            let slot=if ARM==1{
                k::rc_name_find(&t,&nodes,view,false).unwrap() as u32
            }else{
                let mut n=t.root;
                let mut found=u32::MAX;
                while n!=u32::MAX{
                    let row=&nodes[n as usize..];
                    if row[0]==u64::from(view){found=row[1] as u32;break}
                    n=row[if u64::from(view)<row[0]{2}else{3}] as u32;
                }
                found
            };
            values.get(slot as usize).and_then(|rows|{
                let mut p=k::RcNameProbe{lo:0,end:rows.len() as u32};
                loop{
                    let at=if ARM==1{k::rc_name_probe(p).unwrap()}
                        else if p.lo==p.end{1u64<<32}
                        else{u64::from(p.lo+(p.end-p.lo)/2)};
                    if at>>32!=0{break None}
                    let (key,value)=rows[at as usize];
                    if ARM==1{
                        if k::rc_name_step(&mut p,at as u32,key.as_bytes(),name.as_bytes()).unwrap()==1{break Some(value)}
                    }else{
                        match name.cmp(key){
                            std::cmp::Ordering::Equal=>break Some(value),
                            std::cmp::Ordering::Less=>p.end=at as u32,
                            std::cmp::Ordering::Greater=>p.lo=at as u32+1,
                        }
                    }
                }
            })
        };
        digest=digest.wrapping_mul(1099511628211)^hit.unwrap_or(0);
    }
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("View table Rust {}. K and equivalent header plus two vectors {}. Probe {}. Name table Rust {} K {}",
        size_of::<Stock>(),size_of::<k::GDTree>()+2*size_of::<Vec<u64>>(),size_of::<k::RcNameProbe>(),
        size_of::<OrderedMap<&str,u64>>(),size_of::<Vec<(&str,u64)>>());
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
