#![allow(dead_code, private_interfaces)]
use exact_game_core::{Entity, PresentFault, Tick};
use std::cell::{Cell, RefCell};
mod exact_game_store { include!("recording_store.rs"); }
mod present {
    pub type Wake = fn();
    pub mod scopes { pub fn wake_due() {} }
}
struct Column { id: u64 }
struct Schema { columns: Vec<Column> }
struct World { schema: Schema }
impl World { fn tick(&self) -> Tick { Tick(15) } }
struct Read<'w> { recorder: Option<&'w Recorder<'w>>, world: &'w World }
include!("recorder.rs");

fn report(bank: &Dependencies, owner: u32) {
    use Dependency::*;
    let mut list = Vec::new();
    for i in 0..bank.words().count()*64 {
        if bank.has(i) { list.push(Row(i, owner)); }
    }
    list.extend_from_slice(&bank.other);
    let mut words = vec![bank.first,bank.own.len() as u64,bank.other.len() as u64,list.len() as u64];
    for dep in list {
        words.extend(match dep {
            Row(slot,index) => [0,slot as u64,index as u64],
            Column(slot) => [1,slot as u64,0],
            Resource(slot) => [2,slot as u64,0],
            Look(a,b) => [3,a,b],
            Life(index) => [4,index as u64,0],
            Lives => [5,0,0],
            Epoch(index) => [6,index as u64,0],
            Tick => [7,0,0],
            Revision => [8,0,0],
            Reset => [9,0,0],
            Before((hi,lo)) => [10,(u64::from(hi)<<32)|u64::from(lo),0],
        });
    }
    assert!(words.len()<=64);
    words.resize(64,0);
    for value in words { println!("{value}"); }
}
fn run(faults: u64, owned: bool, unwind: bool) {
    let owner = Entity{index:9,generation:4};
    let world = World{schema:Schema{columns:vec![]}};
    let r = Recorder{
        world:&world,active:Cell::new(false),owner:Cell::new(None),wake:Cell::new(None),
        reads:RefCell::default(), outside:RefCell::default(), aborted:Cell::new(false),
        #[cfg(debug_assertions)] faults,
    };
    let read = Read{recorder:Some(&r),world:&world};
    let before = [[17,64,9,4],[16,2,13,0],[16,2,13,0],[6,15,12,0]];
    let during = [
        [17,129,9,4],[17,0,9,4],[17,63,9,4],[17,64,9,4],[17,129,9,4],
        [17,65,9,3],[17,128,2,4],[16,1,7,0],[16,1,7,0],[16,2,13,0],
        [16,3,u64::MAX,123],[16,7,0,0],[6,15,1<<48,0],[6,15,99,0],
        [6,15,200,0],[6,15,15,0],[16,0,127,9],
    ];
    let after = [[16,1,7,0],[6,15,200,0],[6,15,180,0]];
    let observe = |rows:&[[u64;4]]| {
        eprintln!("{}",rows.len());
        for &[op,x,y,z] in rows {
            for w in [op,x,y,z] { eprintln!("{w}"); }
            match op {
                17 => r.row(x as usize,Entity{index:y as u32,generation:z as u32}),
                6 => { read.before(Tick(y)); },
                16 => r.record(match x {
                    0 => Dependency::Row(y as usize,z as u32),
                    1 => Dependency::Column(y as usize),
                    2 => Dependency::Resource(y as usize),
                    3 => Dependency::Look(y,z),
                    7 => Dependency::Tick,
                    _ => unreachable!(),
                }),
                _ => unreachable!(),
            }
        }
    };
    for w in [faults,owned as u64,unwind as u64] { eprintln!("{w}"); }
    observe(&before);
    r.active.set(true);
    r.owner.set(owned.then_some(owner));
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = Recording(&r);
        observe(&during);
        if unwind { panic!("unwind through the read guard"); }
    }));
    assert_eq!(outcome.is_err(),unwind);
    if !r.aborted.get() { observe(&after); }
    for w in [r.active.get(),r.aborted.get(),r.wake.get().is_some()] { println!("{}",u64::from(w)); }
    report(&r.reads.borrow(),owner.index);
    report(&r.outside.borrow(),0);
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for mask in [0,1<<10,1<<12,1<<14] {
        run(mask,true,false);
        run(mask,false,false);
        run(mask,true,true);
    }
}
