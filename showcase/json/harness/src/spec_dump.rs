//! [inferred] Untimed span projection for comparison with the independent Lean grammar.
// @ref LLP 0002.003.002#3-decisions — J4: compare the independent spec with the existing arms
use crate::{Arm, Counts, Engine, MAX_BYTES, Workspace, json_string, padded, parser};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};

pub fn export_cases(list: &str, directory: &str) -> Result<(), String> {
    let directory = Path::new(directory);
    fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let mut paths = String::new();
    let mut metadata = String::new();
    let mut count = 0;
    let mut failure = None;
    crate::differential::for_each_case(list, |label, bytes, expected| {
        if failure.is_some() {
            return;
        }
        let path = if Path::new(label).is_file() {
            Path::new(label).to_path_buf()
        } else {
            let path = directory.join(format!("{count:05}.json"));
            if let Err(e) = fs::write(&path, bytes) {
                failure = Some(e.to_string());
                return;
            }
            path
        };
        paths.push_str(&format!("{}\n", path.display()));
        metadata.push_str(&format!(
            "{{\"index\":{count},\"label\":{},\"expected\":{}}}\n",
            json_string(label),
            expected.map_or("null", |v| if v { "true" } else { "false" })
        ));
        count += 1;
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    fs::write(directory.join("all.txt"), paths).map_err(|e| e.to_string())?;
    fs::write(directory.join("cases.jsonl"), metadata).map_err(|e| e.to_string())?;
    println!("exported {count} cases");
    Ok(())
}

// [inferred] Accepted JSON has no digits outside strings except in numbers. DOM
// discards source positions, so recover them lexically, in order, without using
// either the Rust parser or the Lean parser. DOM still supplies acceptance,
// decoded strings, event order, and numeric kinds. Scalar arms use their own spans.
fn dom_number_spans(src: &[u8]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let (mut i, mut inside, mut escaped) = (0, false, false);
    while i < src.len() {
        let b = src[i];
        if inside {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                inside = false;
            }
            i += 1;
        } else if b == b'"' {
            inside = true;
            i += 1;
        } else if b == b'-' || b.is_ascii_digit() {
            let start = i;
            while i < src.len() && matches!(src[i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
            {
                i += 1;
            }
            spans.push((start, i));
        } else {
            i += 1;
        }
    }
    spans
}

// [inferred] The spec agreement covers the four complete S0 arms; prototype arms have their own differential.
const SPAN_ARMS: [Arm; 4] = [Arm::Rust, Arm::Simdjson, Arm::LaserO3, Arm::LaserO0];

fn run_spans(engine: &mut Engine, input: &[u8], buf: &[u8]) -> bool {
    match engine.arm {
        Arm::Rust => {
            parser::index(input, &mut engine.w) && parser::serial(input, &mut engine.w, true)
        }
        Arm::Simdjson => engine.run(buf, input.len(), 0),
        Arm::LaserO3 | Arm::LaserO0 => {
            let mut count = Counts::default();
            let f = if engine.arm == Arm::LaserO3 {
                crate::json_laser_o3
            } else {
                crate::json_laser_o0
            };
            let valid = unsafe {
                f(
                    buf.as_ptr(),
                    input.len(),
                    3,
                    engine.w.indexes.as_mut_ptr(),
                    engine.w.tape.as_mut_ptr(),
                    engine.w.strings.as_mut_ptr(),
                    &mut count,
                )
            };
            engine.w.nindex = count.indexes;
            engine.w.ntape = count.tape;
            engine.w.nstring = count.strings;
            valid
        }
        Arm::Words
        | Arm::WordsSeparate
        | Arm::Stage2O3
        | Arm::Stage2NoCheck
        | Arm::Stage2Hand
        | Arm::Stage2R3 => {
            unreachable!("not a span-dump arm")
        }
    }
}

fn projection(w: &Workspace, src: &[u8], dom: bool) -> Result<(Vec<u8>, Vec<u8>), String> {
    let (mut out, mut kinds) = (Vec::new(), Vec::new());
    let spans = if dom { dom_number_spans(src) } else { vec![] };
    let mut spans = spans.into_iter();
    for event in &w.tape[..w.ntape] {
        match event.kind {
            5 => {
                out.push(5);
                out.extend((event.b as u64).to_le_bytes());
                out.extend(&w.strings[event.a..event.a + event.b]);
            }
            6..=9 => {
                let (start, end, kind) = if dom {
                    let (start, end) = spans.next().ok_or("DOM has more numbers than source")?;
                    (start, end, event.kind as u8)
                } else {
                    let text =
                        std::str::from_utf8(&src[event.a..event.b]).map_err(|e| e.to_string())?;
                    let kind = if text.contains(['.', 'e', 'E']) {
                        9
                    } else if text.parse::<i64>().is_ok() {
                        7
                    } else {
                        8
                    };
                    (event.a, event.b, kind)
                };
                out.push(6);
                out.extend((start as u64).to_le_bytes());
                out.extend((end as u64).to_le_bytes());
                kinds.push(kind);
            }
            1..=4 | 10..=12 => out.push(event.kind as u8),
            _ => return Err(format!("unexpected event {event:?}")),
        }
    }
    if spans.next().is_some() {
        return Err("source has more numbers than DOM".into());
    }
    Ok((out, kinds))
}

pub fn dump(list: &str, directory: &str) -> Result<(), String> {
    fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let mut outputs = SPAN_ARMS
        .into_iter()
        .map(|arm| {
            fs::File::create(Path::new(directory).join(format!("{}.bin", arm.name())))
                .map(BufWriter::new)
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let list = fs::read_to_string(list).map_err(|e| e.to_string())?;
    for (index, path) in list.lines().filter(|s| !s.is_empty()).enumerate() {
        let input = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let buf = padded(&input, 0x89ab_cdef_0123_4567, 0);
        for (arm, out) in SPAN_ARMS.into_iter().zip(&mut outputs) {
            let (valid, p, kinds) = if input.len() > MAX_BYTES {
                (false, vec![], vec![])
            } else {
                let mut engine = Engine::new(arm, 3, input.len());
                let valid = run_spans(&mut engine, &input, &buf);
                if valid {
                    if arm == Arm::Simdjson {
                        let _ = engine.projection();
                    }
                    let (p, k) = projection(&engine.w, &input, arm == Arm::Simdjson)?;
                    (true, p, k)
                } else {
                    (false, vec![], vec![])
                }
            };
            out.write_all(&[u8::from(valid)])
                .map_err(|e| e.to_string())?;
            out.write_all(&(p.len() as u64).to_le_bytes())
                .map_err(|e| e.to_string())?;
            out.write_all(&(kinds.len() as u64).to_le_bytes())
                .map_err(|e| e.to_string())?;
            out.write_all(&p).map_err(|e| e.to_string())?;
            out.write_all(&kinds).map_err(|e| e.to_string())?;
        }
        if index % 100 == 0 {
            eprintln!("span dump: {index} cases");
        }
    }
    for out in &mut outputs {
        out.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}
