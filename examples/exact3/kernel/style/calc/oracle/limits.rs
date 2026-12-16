use exact_kernel_style::style::calc::ks_observe as q;

fn main() {
    for text in [
        "env(titlebar-area-x, 1px)",
        " env(titlebar-area-x, 1px) ",
        "calc(var(--exact-keyboard-inset-bottom))",
        "1cqw",
        "-1cqw",
        "min(2px, 3%)",
        "calc(2rem)",
        "auto",
        "env(unknown)",
    ] {
        println!("wire identities {text:?} {:?}", q::wire_ids(text));
    }
    // All lengths are encoded directly. A too-long length takes precedence
    // over a short body and an invalid first byte.
    let limit = u32::MAX as usize;
    for len in [limit - 1, limit, limit + 1, usize::MAX] {
        println!("transport {len} {:?}", q::input_len(len));
    }
    let max = 1u32 << 24;
    for n in [max - 1, max, max + 1, u32::MAX] {
        let mut bytes = vec![9];
        bytes.extend(n.to_le_bytes());
        bytes.push(255);
        println!("wire {n} {:?}", q::entry(&bytes));
        if n <= max {
            bytes.resize(n as usize + 5, 0);
            println!("utf8 {n} {:?}", q::entry(&bytes));
        }
    }
    for linked in [false, true] {
        if linked {
            exact_kernel_style::link_segments();
        }
        for text in [
            "calc(var(--exact-safe-area-inset-top, 1px))",
            "calc(env(safe-area-inset-top, 1px))",
            "env(safe-area-inset-top, 1rem)",
            "env(safe-area-inset-top, 1em !)",
            "env(nonexistent, 1rem)",
            "env(viewport-segment-width 0, 1em)",
            "env(viewport-segment-width a 0, 1em)",
            "env(viewport-segment-width 256 0, 1em)",
            "env(viewport-segment-width 0 0, 1em)",
            "env(viewport-segment-width 0 0, 1px)",
            "env(viewport-segment-width 0 0)",
            "calc(env(viewport-segment-width 0 0))",
            "calc(env(viewport-segment-width 0))",
            "calc(env(viewport-segment-width a 0))",
            "calc(env(viewport-segment-width 256 0))",
            "calc(env(unknown-variable))",
            "calc(env(unknown-variable) +1px)",
            "clamp(, 2px, )",
            "calc(1px +2px / 1px)",
        ] {
            println!(
                "{linked} {text:?} {} {}",
                q::decision(text),
                q::owner_decision(text, true)
            );
        }
    }
    for count in [0, 1, 2, 3] {
        println!("segments {count} {:?}", q::grid_edge(count));
    }
}
