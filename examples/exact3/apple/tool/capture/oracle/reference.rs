use std::io::Write;
use std::path::PathBuf;

fn vector(out: &mut impl Write, op: u32, f: u32, text: &str, parts: &[String]) {
    for (i, s) in parts.iter().enumerate() {
        writeln!(out, "{op}\t{f}\t{i}\t{text:?}\t{s:?}").unwrap();
    }
}

fn paths(v: Vec<PathBuf>) -> String {
    v.iter()
        .map(|p| format!("{}\n", p.strip_prefix(crate::root()).unwrap().display()))
        .collect()
}

fn share(out: &mut impl Write) {
    use sharing::*;
    // Includes the original two field-drain variants, session reveal
    // and both open_url selections, plus their whole Boolean product.
    for f in 0u32..66 {
        let (mut h, mut s, mut v) = (String::new(), String::new(), vec![]);
        let input = Some(CapturedInputs {
            clock: true,
            shown: true,
        });
        if f < 64 {
            emit(
                input.filter(|_| f & 32 != 0),
                Commands {
                    field_drain: f & 1 != 0,
                    share: f & 2 != 0,
                    reveal: f & 4 != 0,
                    scheme: f & 8 != 0,
                    open_url: f & 16 != 0,
                },
                &mut v,
                &mut h,
                &mut s,
            );
            vector(out, 0, f, "", &[h, s, paths(v)]);
        } else {
            emit_drain(input.filter(|_| f & 1 != 0), &mut v, &mut h, &mut s);
            vector(out, 1, f - 64, "", &[h, s, paths(v)]);
        }
    }
}
