mod script_probe {
    use super::*;
    use std::cell::RefCell;
    thread_local!(static TRACE:RefCell<Vec<u64>>=RefCell::new(Vec::new()));
    pub(super) fn start() {
        TRACE.with(|a| a.borrow_mut().clear());
    }
    pub(super) fn dispatch(tag: u64) {
        TRACE.with(|a| a.borrow_mut().push(tag));
    }
    pub(super) fn finish(tag: u8, fail: bool, actions: &[ScriptAction]) {
        let mut trace = vec![fail as u64];
        TRACE.with(|a| trace.extend(a.borrow().iter().copied()));
        emit(tag, &trace, actions);
    }
    pub(super) fn encode(action: &ScriptAction, b: &mut Vec<u64>) {
        let sample = |tag: u64, s: &PointerSample, n: usize| {
            [
                tag,
                s.pointer_id as u64,
                s.phase as u64,
                s.x.to_bits(),
                s.y.to_bits(),
                s.time_s.to_bits(),
                s.edge.leading.to_bits(),
                s.edge.trailing.to_bits(),
                n as u64,
            ]
        };
        match action {
            ScriptAction::Down {
                sample: s,
                hit_chain,
            } => {
                b.extend(sample(0, s, hit_chain.len()));
                b.extend(hit_chain);
            }
            ScriptAction::Sample(s) => b.extend(sample(1, s, 0)),
            ScriptAction::Advance(t) => b.extend([2, t.to_bits()]),
            ScriptAction::DetachNode(node) => b.extend([3, *node]),
            ScriptAction::SetNodeEnabled { node, enabled } => b.extend([4, *node, *enabled as u64]),
            ScriptAction::InterruptAll(t) => b.extend([5, t.to_bits()]),
        }
    }
    pub(super) fn emit(tag: u8, arg: &[u64], actions: &[ScriptAction]) {
        let mut b = vec![tag];
        b.extend(u32::try_from(arg.len()).unwrap().to_le_bytes());
        let mut words = arg.to_vec();
        for a in actions {
            encode(a, &mut words);
        }
        for w in words {
            b.extend(w.to_le_bytes());
        }
        let mut bytes = u32::try_from(b.len()).unwrap().to_le_bytes().to_vec();
        bytes.extend(b);
        println!(
            "SCRIPT {}",
            bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    // CASES
    #[test]
    fn scripted() {
        let mut state = 0x4a2f9u32;
        for i in 0..64 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let t = (state as f64) / 4096.;
            let steps = i % 9;
            let chain = [state as u64, u64::MAX, 0];
            let script = GestureScript::new()
                .drag(1, &chain, [t, -6.], [7., 10.], 0., 0.25, steps, i % 2 == 0)
                .two_finger(
                    2,
                    u32::MAX,
                    &chain,
                    [2., t],
                    10.,
                    21.,
                    -t,
                    t,
                    0.3,
                    0.8,
                    steps,
                    i % 3 != 0,
                )
                .down_at_edge(
                    4,
                    &chain,
                    [t, t],
                    0.9,
                    EdgeDistances {
                        leading: 1.,
                        trailing: 2.,
                    },
                )
                .push(ScriptAction::Advance(1.))
                .push(ScriptAction::DetachNode(8))
                .push(ScriptAction::SetNodeEnabled {
                    node: 4,
                    enabled: false,
                })
                .push(ScriptAction::SetNodeEnabled {
                    node: 4,
                    enabled: true,
                })
                .push(ScriptAction::InterruptAll(1.1))
                .push(ScriptAction::Advance(0.))
                .push(ScriptAction::Advance(2.));
            let _ = script.run_arena(&mut GestureArena::new());
            let _ = script.run_runtime(&mut GestureRuntime::new(), &mut Engine::new());
        }
    }
}
