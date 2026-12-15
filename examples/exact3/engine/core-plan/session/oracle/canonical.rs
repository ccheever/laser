fn canonical_cases(empty: &Plan, stateful: &Plan) {
    let route = contract::compile(include_str!("route.contract")).unwrap();
    let mixed = contract::compile(
        r#"component App:
  state n = -7.25
  state label = "🌿"
  state on = true
  state items = ["a", "two", "three"]
  view:
    text label
"#,
    )
    .unwrap();
    for (name, p) in [
        ("plain", empty),
        ("state", stateful),
        ("mixed", &mixed),
        ("router", &route),
    ] {
        let trace = format!("canonical_{name}");
        let mut s = launch(&trace, p, 0.25, true).unwrap();
        advance(&trace, &mut s, 11.5);
        canonical_sample(&trace, p, &s, 0.25, &[], 8);
    }
}

fn canonical_sample(
    trace: &str,
    p: &Plan,
    s: &Session,
    settled: f64,
    timers: &[u64],
    options_count: u64,
) {
    use exact_core_plan::CanonicalPlanOptions;
    let size = 16
        + s.open_modals()
            .unwrap_or_default()
            .iter()
            .map(|m| m.len() + 8)
            .sum::<usize>()
        + timers.len() / 2
        + timers.chunks_exact(2).filter(|t| t[0] != 0).count() * 8;
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    let router = p.router.map_or(0, |id| id.0 as u64 + 1);
    let mounted = s.open_modals().is_some();
    if mounted {
        for i in 0..p.slots.len() {
            if i as u64 + 1 != router {
                bytes.extend_from_slice(&s.slot(SlotsId(i as u32)).unwrap().to_bytes());
            }
            ends.push(bytes.len() as u64);
        }
    }
    for flags in 0..options_count {
        let options = CanonicalPlanOptions {
            force_opaque_seed: flags & 1 != 0,
            omit_first_slot_seed: flags & 2 != 0,
            quadratic_rescan_seed: flags & 4 != 0,
            ..Default::default()
        };
        let mut out = vec![0xaa, 0xfe];
        let mut opaque = Vec::new();
        let mut violations = Vec::new();
        let mut work = 19;
        let (_, tickets) = s.canonical_encode(
            &[],
            options,
            &mut out,
            &mut opaque,
            &mut violations,
            &mut work,
        );
        assert!(tickets.is_empty() && violations.is_empty());
        assert_eq!(out[..2], [0xaa, 0xfe]);
        if !opaque.is_empty() {
            assert_eq!(opaque, ["Core.seed_opaque"]);
        }
        let mut prefix = 13;
        if mounted {
            prefix += 16;
            for (i, &end) in ends.iter().enumerate() {
                let start = if i == 0 { 0 } else { ends[i - 1] };
                if i as u64 + 1 != router && !(options.omit_first_slot_seed && i == 0) {
                    prefix += 12 + (end - start) as usize;
                }
            }
        }
        if router == 0 {
            assert_eq!(out.len(), 2 + prefix + if mounted { 2 + size } else { 0 });
        }
        if mounted {
            canonical_tail_pages(trace, timers, &out[out.len() - size..]);
        }
        for (page, chunk) in out[2..2 + prefix].chunks(56).enumerate() {
            let mut answer = vec![prefix as u64, (work - 19) as u64, opaque.len() as u64];
            for b in chunk.chunks(8) {
                let mut word = [0; 8];
                word[..b.len()].copy_from_slice(b);
                answer.push(u64::from_le_bytes(word));
            }
            record_bytes(
                trace,
                58,
                &bytes,
                &ends,
                &[page as u64 * 56, settled.to_bits(), flags, router],
                0,
                &answer,
            );
        }
    }
}

fn canonical_tail(trace: &str, p: &Plan, s: &mut Session, armed: &[(usize, f64)]) {
    let mut timers = vec![0; p.timers.len() * 2];
    for &(i, deadline) in armed {
        timers[i * 2] = 1;
        timers[i * 2 + 1] = deadline.to_bits();
    }
    for id in ["", "01234567", "a\0🌿".repeat(17).as_str(), "01234567"] {
        s.open_modal(id);
        record(trace, 6, id, &[], &[], 0, &[]);
    }
    canonical_sample(trace, p, s, 1024.5, &timers, 1);
}

fn canonical_tail_pages(trace: &str, timers: &[u64], bytes: &[u8]) {
    for (page, chunk) in bytes.chunks(56).enumerate() {
        let mut answer = vec![bytes.len() as u64, 0, 0];
        for b in chunk.chunks(8) {
            let mut word = [0; 8];
            word[..b.len()].copy_from_slice(b);
            answer.push(u64::from_le_bytes(word));
        }
        record(trace, 59, "", timers, &[page as u64 * 56], 0, &answer);
    }
}
