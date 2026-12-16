#![allow(dead_code)]
#[path="tickets_def.rs"]
mod paged_index;
use paged_index::Index;

fn main() {
    let mut maps=[Index::new(),Index::new()];
    let mut commands=Vec::new();
    for i in 0..135i32 {
        commands.push((0,0,(i*67)%137-68,100+i as u32));
    }
    commands.push((4,0,0,0));
    for (i,key) in [-1,0,1,-2,32,12,-32,-66,65,21,5,39,2,68].into_iter().enumerate() {
        commands.push((1,0,key,0));
        commands.push((3,1,key,0));
        commands.push((2,1,key,500+i as u32));
    }
    commands.push((4,0,0,0));
    for i in 0..17 {
        commands.push((0,0,100+i,1000+i as u32));
        commands.push((0,1,-100-i,2000+i as u32));
    }
    for i in 0..8 {
        commands.push((5,0,0,0));
        commands.push((3,1,-100-i,0));
    }
    commands.extend([(0,0,100,777),(2,0,100,888),(3,0,100,0),(3,1,100,0),
                     (1,1,999,0),(1,0,100,0),(0,0,i32::MIN,u32::MAX),(0,1,i32::MAX,0)]);
    for (op,i,key,slot) in commands {
        eprintln!("{op}\n{i}\n{}\n{slot}",key as u32);
        let old=match op {
            0=>maps[i].insert_if_absent(key,slot).map(|s|(key,s)),
            1=>maps[i].remove_entry(&key),
            2=>{
                let old=maps[i].get(&key).map(|(&k,&s)|(k,s));
                if old.is_some() {maps[i].update_slot(&key,slot);}
                old
            },
            3=>maps[i].get(&key).map(|(&k,&s)|(k,s)),
            4=>{maps[1-i]=maps[i].clone();None},
            5=>maps[i].pop_first(),
            _=>unreachable!(),
        };
        println!("{}\n{}",old.map_or(u64::MAX,|x|u64::from(x.0 as u32)),
                 old.map_or(u64::MAX,|x|u64::from(x.1)));
        for m in &maps {
            println!("{}\n{}",m.len(),m.first_key().map_or(u64::MAX,|k|u64::from(*k as u32)));
        }
    }
}
