use crate::tools_k::ffi;

impl Sim {
    pub fn permuted(&mut self, seed: u64) -> Sim {
        let mut ops = [ffi::GcOrderDependence::default(); 2];
        assert!(ffi::gc_tools_twin(seed, &mut ops).unwrap());
        assert_eq!(ops[0].command, 12);
        let twin = self.checkpoint().open();
        assert_eq!(ops[1].command, 13);
        twin.world.store.work().permute(Some(ops[1].remaining));
        twin
    }
}

fn section(s: &Section) -> u32 {
    use Section::*;
    match s {
        Identity => 1,
        Schema => 2,
        Clock => 3,
        Arguments => 4,
        ContentArguments => 5,
        Allocator => 6,
        Component(_) => 7,
        Resource(_) => 8,
        Input => 9,
        Messages => 10,
        Cues => 11,
        Emitted => 12,
        Capability(_) => 13,
    }
}

pub fn first_order_dependence(a: &Sim, b: &Sim, script: &Script) -> Option<OrderDependence> {
    let events = script.events.len().try_into().unwrap();
    let mut state = [ffi::GcToolsTrial {
        last: 0,
        cursor: 0,
        events,
        tick: a.tick().0,
        other: b.tick().0,
        remaining: script.ticks,
    }];
    let mut ops = [ffi::GcOrderDependence::default(); 16];
    let (mut x, mut y) = (None, None);
    let mut found = None;
    let (mut skip, mut tag) = (false, 0);
    loop {
        let n = ffi::gc_tools_batch(&mut state, skip, tag, &mut ops).unwrap();
        for op in &ops[..n as usize] {
            match op.command {
                1 => x = Some(a.order_copy()),
                2 => y = Some(b.order_copy()),
                3 | 4 => {
                    let sim = if op.command == 3 { &mut x } else { &mut y };
                    sim.as_mut()
                        .unwrap()
                        .input(script.events[op.event as usize].clone())
                        .unwrap_or_else(|e| panic!("order test script: {e}"));
                }
                5 => x.as_mut().unwrap().step(1),
                6 => y.as_mut().unwrap().step(1),
                7 => {
                    let left = x.as_ref().unwrap();
                    found = first_difference(&left.save(), &y.as_ref().unwrap().save())
                        .expect("the simulations' own saves are read");
                    tag = 0;
                    skip = false;
                    if let Some(d) = &found {
                        tag = section(&d.section);
                        skip = left.world.store.work().fault(Fault::OrderSkipsEmitted);
                    }
                }
                8 => {
                    return Some(OrderDependence {
                        tick: Tick(op.tick),
                        difference: found.unwrap(),
                    })
                }
                9 => return None,
                10 => {
                    assert_eq!(
                        a.tick(),
                        b.tick(),
                        "order test needs simulations at the same tick"
                    );
                    unreachable!()
                }
                _ => panic!("invalid order trial"),
            }
        }
    }
}
