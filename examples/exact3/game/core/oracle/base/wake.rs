#![allow(dead_code)]
use exact_game_core::Tick;
use exact_game_store::PreparedMap;
use std::cell::Cell;
mod read {
    use super::*;
    include!("dependency.rs");
}
use read::Dependency as Dep;

struct Read<'a> { world: &'a World }
struct World(Tick);
impl World { fn tick(&self) -> Tick { self.0 } }
enum PresentFault { ScanResourceUsers }
#[derive(Default,Clone,Copy)]
struct Costs { user_steps: u64 }
#[derive(Default)]
struct Group { users: PreparedMap<(Dep,u32),()> }
struct Outside { other: Vec<Dep> }
struct Scopes {
    outside: Outside,
    groups: Vec<Group>,
    tick: Tick,
    cost: Cell<Costs>,
    scan: bool,
}
impl Scopes {
    fn count(&self, f: impl FnOnce(&mut Costs)) {
        let mut c = self.cost.get();
        f(&mut c);
        self.cost.set(c);
    }
    fn fault(&self, _: PresentFault) -> bool { self.scan }
}
include!("wake_due.rs");

fn main() {
    let edge=1u64<<32;
    let mut scopes=Scopes {
        outside: Outside{other:vec![Dep::Tick,Dep::Before(read::tick_key(Tick(edge)))]},
        groups: (0..5).map(|_|Group::default()).collect(),
        tick:Tick(0), cost:Cell::default(), scan:false,
    };
    let mut bank=vec![(u64::MAX,7u64,0u64),(u64::MAX,10,edge)];
    for (g,group) in scopes.groups.iter_mut().enumerate() {
        for i in (0..41u32).rev() {
            let key=if i==40 {u32::MAX} else {i};
            let scope=((g as u64)<<32)|u64::from(key);
            let tick=[1,3,7,edge-1,edge,edge+1,u64::MAX-1,u64::MAX][(i as usize+g)%8];
            let (dep,tag,a)=if g==3 || i%6==0 {
                (Dep::Tick,7,0)
            } else {
                (Dep::Before(read::tick_key(Tick(tick))),10,tick)
            };
            group.users.insert(1,(dep,key),());
            bank.push((scope,tag,a));
        }
        group.users.commit(1);
        group.users.settle();
    }
    for (scope,tag,a) in bank { eprintln!("{scope}\n{tag}\n{a}\n0"); }
    for (prior,now) in [(0,0),(0,1),(1,3),(2,9),(7,edge-1),(edge-1,edge),
                        (edge,edge+1),(edge+1,1),(0,u64::MAX),(u64::MAX-1,u64::MAX),(u64::MAX,u64::MAX)] {
        eprintln!("{prior}\n{now}");
        scopes.tick=Tick(prior);
        let world=World(Tick(now));
        let read=Read{world:&world};
        let outside=wake_due(&scopes,&read,None,&mut Vec::new());
        println!("{}",u64::from(outside.is_some()));
        if let Some(dep)=outside { assert_eq!(dep,Dep::Before(read::tick_key(Tick(edge)))); }
        for g in 0..5 {
            let mut ids=vec![42u32];
            assert!(wake_due(&scopes,&read,Some(g),&mut ids).is_none());
            println!("{}",ids.len());
            println!("{}",ids.iter().fold(0u64,|h,&v| h.wrapping_mul(257).wrapping_add(u64::from(v))));
        }
    }
}
