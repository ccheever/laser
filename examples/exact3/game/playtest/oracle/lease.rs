pub fn run() {
    // Operations are encoded as verb, player, lease byte and action/view.
    // 0xff omits the lease, zero denotes an explicitly empty identifier.
    let mut trace = vec![
        [1, 0, 0, 1],
        [1, 0, 1, 1],
        [5, 0, 1, 2],
        [1, 0, 2, 2],
        [1, 1, 3, 1],
        [4, 0, 255, 0],
        [1, 0, 1, 1],
        [1, 0, 4, 1],
        [2, 0, 4, 1],
        [0, 0, 4, 1],
        [5, 2, 5, 7],
        [5, 2, 5, 2],
        [6, 2, 5, 2],
        [7, 2, 5, 7],
        [7, 2, 5, 2],
        [1, 1, 3, 2],
        [3, 1, 3, 0],
        [0, 0, 7, 0],
        [1, 2, 7, 0],
        [5, 0, 255, 3],
        [6, 0, 8, 3],
        [4, 0, 255, 0],
        [1, 1, 11, 1],
        [5, 1, 11, 8],
        [3, 1, 11, 0],
        [7, 1, 11, 8],
    ];
    let mut seed = 73u32;
    for _ in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        trace.push([
            ((seed >> 13) & 7) as u8,
            ((seed >> 20) % 3) as u8,
            ((seed >> 17) % 10) as u8,
            ((seed >> 2) % 4) as u8,
        ]);
    }
    for i in 0..3 {
        trace.push([4, i, 255, 0]);
    }
    for i in 20..85 {
        trace.push([0, 0, i, 0]);
    }
    trace.extend([[1, 0, 20, 1], [1, 1, 21, 1]]);
    for cases in [&trace[..22], &trace[..72], &trace[..]] {
        let mut s = new_session();
        let mut row = Vec::new();
        for &[op, p, g, k] in cases {
            let name = format!("k{k}");
            let key = if g == 0 {
                String::new()
            } else {
                format!("{}", g as char)
            };
            let id = (g != 255).then_some(key.as_str());
            let player = Player(p);
            let result = match op {
                0 => s.tap_leased(player, name, 1, id),
                1 => s.press_leased(player, name, id),
                2 => s.release_leased(player, name, id),
                3 => s.release_all_leased(player, id).map(|_| ()),
                4 => s.reset_input(player).map(|_| ()),
                _ => s.pointer_leased(
                    player,
                    ViewId(k as u32),
                    [PointerPhase::Down, PointerPhase::Move, PointerPhase::Up][op as usize - 5],
                    1.,
                    2.,
                    [16, 16],
                    1.,
                    id,
                ),
            };
            let code = match result {
                Ok(()) => 0,
                Err(PlaytestError::InvalidGestureId(_)) => 1,
                Err(PlaytestError::GestureRetired(_)) => 3,
                Err(PlaytestError::GestureOwned { .. }) => 4,
                Err(e) => panic!("{e}"),
            };
            let obs = s.observe(ObserveMask::STATE, &LookFilter::default(), ViewId(0));
            row.extend([
                op,
                p,
                g,
                k,
                code,
                u8::try_from(obs.active_gestures.len()).unwrap(),
                u8::try_from(obs.active_pointers.len()).unwrap(),
            ]);
            for (p, g) in obs.active_gestures {
                row.extend([p, g.as_bytes()[0]]);
            }
            for (p, v) in obs.active_pointers {
                row.extend([p, v as u8]);
            }
        }
        crate::emit("lease", &row);
    }
}
