#[derive(Copy, Clone, Debug, PartialEq, Default)]
struct Slot {
    root: u64, payload: u64, generation: u64, durable: u64, ends: [u64;2], synced: bool,
}
#[derive(Debug, PartialEq)]
enum Event { Ends, Put(u64, Slot, u64), Barrier }
#[derive(Debug, PartialEq)]
struct Snapshot {
    error: Option<(std::io::ErrorKind,String)>,
    slots: [Option<Slot>;4],
    current: u64,
    durable: Option<usize>,
    class: Option<(usize,usize,u64)>,
    calls: Vec<Event>,
    covered: bool,
    selected: usize,
    pair: Option<std::io::ErrorKind>,
}

// Project the next request from the actual Rust method, stopping the
// host at the failed operation. A successful run supplies every prefix.
fn head_action(mode:u32, completed:u32, failed:bool, current:u64, pending:bool, target:u32)->u32 {
    let n = completed as usize;
    let class = if mode == 2 {
        (target != 4).then_some((target as usize, (target as usize+1)%4))
    } else {
        pending.then_some((1,2))
    };
    let states = original::run(mode,target as usize,current,class,None,None,
                               if failed {n} else {0},"");
    let state = &states[0];
    if let Some(event) = state.calls.get(n) {
        return match event {
            Event::Ends => 6,
            Event::Put(_,s,151) if s.synced => 12,
            Event::Put(_,s,_) if s.synced => 8,
            Event::Put(..) if state.calls[n-1]==Event::Barrier => 10,
            Event::Put(..) => 7,
            Event::Barrier => 9,
        }
    }
    assert_eq!(state.calls.len(),n);
    let restored = state.class.is_some();
    match state.error.as_ref().map(|e| e.0) {
        Some(std::io::ErrorKind::InvalidData) => 3,
        Some(std::io::ErrorKind::StorageFull) => if restored {4} else {2},
        Some(std::io::ErrorKind::PermissionDenied) => if restored {5} else {1},
        None if n==0 => 0,
        None => 11,
        _ => unreachable!(),
    }
}

// Compare actual requests, errors, retained images and class after the cut
// and after retry. Include a slot which is itself the durable head.
fn head_history(mode:u32, current:u64, seed:u64, i:usize) {
    let target=(seed as usize >> 11)%4;
    let slot=|shift:u32| {let n=(seed>>shift) as usize%5; (n<4).then_some(n)};
    let durable=slot(13);
    let first=slot(21);
    let class=slot(29).map(|n|(n,(seed as usize>>7)%4));
    let defect=["","RestsOnFirstHead","HeadOverSynced"][i%3];
    let fail=(seed as usize>>3)%5;
    let a=original::run(mode,target,current,class,first,durable,fail,defect);
    let b=candidate::run(mode,target,current,class,first,durable,fail,defect);
    assert_eq!(a,b,"i={i} seed={seed} mode={mode} current={current} fail={fail} class={class:?} defect={defect} durable={durable:?} first={first:?}");
}
