// Attach only after independent Rust harvest. The original private methods
// remain the oracle for generated typed inputs, including late matches.
#[allow(dead_code)]
#[path = "at_reference.rs"]
mod reference;
mod k {
    include!(concat!(env!("AT_WORK"), "/abi/apple_tool.rs"));
}
use exact_plan::EventKind;
use reference::gesture_hooks as rust;

fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 32) as usize
}

fn main() {
    let [mut plan, _] = reference::pan_plans();
    let row = plan.handlers[0].clone();
    let mut state = 0x6576_656e_7473_3031u64;
    let mut events = Vec::new();
    let mut plans = 0usize;
    let mut singles = 0usize;
    for i in 0..1_000_000 {
        let event = EventKind::ALL[next(&mut state) % EventKind::ALL.len()];
        assert_eq!(rust::is_gesture_commit(event), k::at_is_gesture_commit(event as u8).unwrap(),
                   "event {i} byte {}", event as u8);
        singles += 1;
        events.clear();
        plan.handlers.clear();
        let n = match i % 128 {
            0 => 0,
            1 => 1,
            2 => 256,
            _ => next(&mut state) % 32,
        };
        for j in 0..n {
            let event = match i % 4 {
                0 if j + 1 == n => EventKind::Pan,
                0 | 1 => EventKind::ALL[0],
                _ => EventKind::ALL[next(&mut state) % EventKind::ALL.len()],
            };
            plan.handlers.push(exact_plan::HandlersRow { event, ..row.clone() });
            events.push(event as u8);
        }
        assert_eq!(rust::plan_uses_gesture_commits(&plan),
                   k::at_plan_uses_gesture_commits(&events).unwrap(),
                   "plan {i} bytes {events:?}");
        plans += 1;
    }
    println!("{{\"individual\":{singles},\"plans\":{plans}}}");
}
