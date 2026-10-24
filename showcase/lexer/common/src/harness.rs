use crate::{project, token_bound, LexFn, LexOut, Padded, Refusal, Token};
use std::fmt::Write as _;
use std::hint::black_box;
use std::io::{self, Write as _};
use std::time::Instant;

/// [inferred] Identical CLI, allocation, and timing boundary for every arm.
// @ref LLP 0002.003#114-decided-without-asking — every arm links the same harness
pub fn harness_main(name: &str, lex: LexFn) -> ! {
    fn json_text(s: &str) -> String {
        let mut out = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    let run = || -> Result<(), Box<dyn std::error::Error>> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let usage =
            "usage: --project <file> | --spans <file> | --bench <file> --iters N [--warmup W]";
        if args.len() < 2 {
            return Err(usage.into());
        }
        let mode = args[0].as_str();
        if !matches!(mode, "--project" | "--spans" | "--bench") {
            return Err(usage.into());
        }
        let mut iters = None;
        let mut warmup = None;
        let mut p = 2;
        while p < args.len() && mode == "--bench" {
            let value: usize = args.get(p + 1).ok_or(usage)?.parse()?;
            match args[p].as_str() {
                "--iters" if iters.is_none() => iters = Some(value),
                "--warmup" if warmup.is_none() => warmup = Some(value),
                _ => return Err(usage.into()),
            }
            p += 2;
        }
        if p != args.len() || (mode == "--bench" && iters.unwrap_or(0) == 0) {
            return Err(usage.into());
        }
        let src = std::fs::read(&args[1])?;
        std::str::from_utf8(&src)?;
        let padded = Padded::new(&src);
        let mut toks = vec![Token::default(); token_bound(src.len())];
        let mut refs = [Refusal::default(); 20];
        let mut call = || unsafe {
            black_box(lex(
                black_box(padded.as_ptr()),
                black_box(src.len()),
                black_box(toks.as_mut_ptr()),
                black_box(toks.len()),
                black_box(refs.as_mut_ptr()),
            ))
        };
        let mut out = LexOut::default();
        let mut times = Vec::with_capacity(iters.unwrap_or(0));
        if mode == "--bench" {
            for _ in 0..warmup.unwrap_or(5) {
                black_box(call());
            }
            // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — only the lex call is timed
            for _ in 0..iters.unwrap() {
                let start = Instant::now();
                out = call();
                let elapsed = start.elapsed().as_nanos();
                times.push(elapsed);
            }
        } else {
            out = call();
        }
        if out.ntok > toks.len() || out.nref > 20 || out.consumed > src.len() {
            return Err(format!("invalid LexOut: {out:?}").into());
        }
        let mut stdout = io::BufWriter::new(io::stdout().lock());
        match mode {
            "--project" => stdout.write_all(project(&src, out, &toks, &refs).as_bytes())?,
            "--spans" => {
                writeln!(
                    stdout,
                    "ntok {} nref {} consumed {}",
                    if out.nref == 0 { out.ntok } else { 0 },
                    out.nref,
                    out.consumed
                )?;
                if out.nref == 0 {
                    for t in &toks[..out.ntok] {
                        writeln!(
                            stdout,
                            "{} {} {} {} {}",
                            t.col_kind & 255,
                            t.start,
                            t.end,
                            t.line,
                            t.col_kind >> 8
                        )?;
                    }
                } else {
                    for r in &refs[..out.nref] {
                        writeln!(stdout, "ref {} {} {}", r.id, r.line, r.col)?;
                    }
                }
            }
            _ => {
                times.sort_unstable();
                let len = times.len();
                let median = if len % 2 == 0 {
                    (times[len / 2 - 1] as f64 + times[len / 2] as f64) / 2.0
                } else {
                    times[len / 2] as f64
                };
                writeln!(stdout, "{{\"arm\":{},\"file\":{},\"bytes\":{},\"bytes_consumed\":{},\"ns_median\":{},\"ns_min\":{},\"ns_p90\":{},\"iters\":{},\"tokens\":{},\"refusals\":{}}}", json_text(name), json_text(&args[1]), src.len(), out.consumed, median, times[0], times[(9 * len).div_ceil(10) - 1], len, out.ntok, out.nref)?;
            }
        }
        stdout.flush()?;
        Ok(())
    };
    match run() {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
