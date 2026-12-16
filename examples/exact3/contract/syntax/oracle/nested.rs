// Generate mixed controls and leaf statements from seed 0x5ca7103d.
// Both implementations lex the original text. The Rust probe appends
// accessors in scratch, leaving every original parser method in place.
include!(env!("K_ACTION_ABI"));
use cs_capture::parser::statement_capture;
use std::fmt::Write;

fn main() {
    let n = 1_000_000;
    let mut tokens = [0; 16384];
    let mut text = [0; 8192];
    let mut stack = [0; 8192];
    let mut raw = [0; 16384];
    let mut rows = [0; 8192];
    let mut cells = [0; 8192];
    let mut ranges = [0; 4096];
    let mut kinds = [0; 2048];
    let mut edges = [0; 2048];
    let mut buf = [0; 8192];
    let mut side = [0; 4096];
    let mut events = [0; 4096];
    let mut msg = [0; 2048];
    let mut maps = [0; 2048];
    let mut view = [0; 8192];
    let mut seed = 0x5ca7_103d_u32;
    let mut next = |lim| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 9) % lim
    };

    let mut refused = 0;
    let mut success = 0;
    let mut bytes = 0;
    let mut peak = 0;
    let mut issued = [0; 10];
    let mut input = String::new();
    for i in 0..n {
        input.clear();
        let levels = 1 + next(8u32);
        let mut pad = String::new();
        let mut tail = String::new();
        for j in 0..levels {
            if j > 0 && next(3) == 0 {
                writeln!(input, "{pad}/- z = 2").unwrap();
            }
            let subject = ["x", "(v)", "a + b", "load(3)", "x == 0", "x ?? 2"][next(6) as usize];
            match next(6) {
                0 => {
                    writeln!(input, "{pad}match {subject}:\n{pad}  case Blue:").unwrap();
                    tail.insert_str(0, &format!("{pad}  case Red:\n{pad}    retry q\n"));
                    pad += "    ";
                }
                1 => {
                    writeln!(input, "{pad}match {subject}:\n{pad}  case some(v):").unwrap();
                    tail.insert_str(0, &format!("{pad}  case none:\n{pad}    more q\n"));
                    pad += "    ";
                }
                k => {
                    writeln!(input, "{pad}if {subject}:").unwrap();
                    match k {
                        2 => tail.insert_str(
                            0,
                            &format!("{pad}elif y:\n{pad}  x = 1\n{pad}else:\n{pad}  refresh q\n"),
                        ),
                        3 => tail.insert_str(0, &format!("{pad}/- else if z:\n{pad}  v = 2\n")),
                        4 => tail.insert_str(0, &format!("{pad}else:\n{pad}  f()\n")),
                        _ => {}
                    }
                    pad += "  ";
                }
            }
        }
        let leaf = [
            "x=3",
            "let b = 1",
            "send result = fetch()",
            "text(4)",
            "refresh data",
            "retry x",
            "bad",
            "a 1",
            "if y:",
            "x = ",
            "if q {",
            "more z",
            "f(3, a=2)",
            "let a = b ?? c",
            "a = 3 4",
            "/- b=3",
        ][next(16) as usize];
        writeln!(input, "{pad}{leaf}").unwrap();
        input += &tail;
        let depth = if next(4) == 0 { 53 + next(12) } else { 0 };
        let (end, rust) = statement_capture(&input, depth as usize);
        bytes += input.len();
        let src = input.as_bytes();
        let lexed = cs_lex(
            src,
            1,
            1,
            87,
            0,
            &mut raw,
            &mut tokens,
            &mut [0; 128],
            &mut text,
            &mut stack,
        )
        .unwrap();
        assert_eq!((lexed.status, lexed.errors), (0, 0), "{input}");
        let mut state = [0; 24];
        state[1] = lexed.count;
        state[7] = 1;
        state[8] = depth;
        let r = cs_p_action(
            &tokens[..lexed.count as usize * 11],
            &text,
            &[],
            &[],
            &mut state,
            &mut rows,
            &mut cells,
            &mut ranges,
            &mut kinds,
            &mut edges,
            &mut buf,
            &mut stack,
            &mut side,
            &mut events,
            &mut msg,
            &mut maps,
        )
        .unwrap();
        let got = std::str::from_utf8(&msg[..state[14] as usize]).unwrap();
        assert_eq!(
            (state[0] as usize, state[8]),
            (end, depth),
            "i={i} {input} {rust:?} {} {} {got}",
            r.status,
            r.value
        );
        match rust {
            Ok((tag, _, span)) => {
                assert_eq!(r.status, 0, "{input} {got}");
                let k = r.value as usize * 4;
                assert_eq!(rows[k], 51);
                let variant = rows[k + 1] as usize;
                issued[variant] += 1;
                assert_eq!(tag, variant.min(8));
                let s = cells[rows[k + 3] as usize - 1] as usize;
                let at = rows[4 * s + 2] as usize;
                assert_eq!(
                    cells[at..at + 4],
                    [span.line as u64, span.col as u64, span.end_col as u64, 87]
                );
                // The CLI and lowering accessors must accept every
                // accepted grammar result on its original buffers.
                let size = state.map(|w| w as usize);
                let used = cs_p_tree_view(
                    r.value,
                    &rows[..4 * size[16]],
                    &cells[..size[17]],
                    &ranges[..2 * size[18]],
                    &kinds[..size[18]],
                    &edges[..size[19]],
                    &buf[..size[20]],
                    &mut view,
                ).unwrap() as usize;
                assert!((6..=view.len()).contains(&used), "{input}");
                assert_eq!(view[..5], [r.value, 51, variant as u32, 87, 0]);
                let mut next_record = 0;
                while next_record < used {
                    let node = view[next_record] as usize;
                    let kind = view[next_record + 1];
                    assert_eq!(rows[4 * node], kind);
                    assert_eq!(rows[4 * node + 1], view[next_record + 2]);
                    let children = view[next_record + 5] as usize;
                    next_record += 6;
                    for &target in &view[next_record..next_record + children] {
                        assert_eq!(rows[4 * target as usize], kind);
                    }
                    next_record += children;
                }
                assert_eq!(next_record, used);
                success += 1;
                peak = peak.max(state[16]);
            }
            Err(e) => {
                let id = match r.status {
                    20 => "syntax-statement-depth",
                    21 => "syntax-expected-name",
                    23 | 24 => "syntax-expected-statement",
                    25 => "syntax-expected-newline",
                    38 => "syntax-empty-block",
                    42 => "syntax-legacy-brace-block",
                    202 if r.value == 107 => "syntax-expected-expression",
                    _ => panic!("unexpected status {}/{} on {input}", r.status, r.value),
                };
                assert_eq!(id, e.id, "i={i} {input}");
                assert_eq!(
                    got, e.message,
                    "i={i} {input} {e:?} {state:?} {} {}",
                    r.status, r.value
                );
                assert_eq!(
                    state[10..14],
                    [e.span.line, e.span.col, e.span.end_col, 87],
                    "i={i} {input}"
                );
                refused += 1;
            }
        }
    }
    assert_eq!(success + refused, n);
    assert_eq!(issued[..7], [0; 7]);
    println!(
        "{n} nested inputs, {bytes} bytes, {success} roots, {refused} refusals, {peak} peak rows"
    );
    println!(
        "{} if, {} option, {} multi-arm",
        issued[7], issued[8], issued[9]
    );
}
