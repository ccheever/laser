// In scratch the driver includes build.rs verbatim as a private module,
// then appends an accessor for Table and the original generation statements.
mod k {
    include!(concat!(env!("XCLI_BUILD"), "/abi/manual.rs"));
}
use exact_cli::{schema, spec::OpSpec};
use serde_json::Value;

fn table(seed: u32, i: u32, minimum: &str) -> Vec<u8> {
    let pad = " ".repeat((seed % 9) as usize);
    let prefix = format!("# {seed}\n{pad}");
    let depth = (seed % 9) as usize;
    let raw = match i % 16 {
        0 => minimum.replace("summary=\"one\"", &format!("summary=\"row {seed} é\"")),
        1 => format!("hosts=[\"x{seed}\",\n{seed}]"),
        2 => format!("budget={{verbs=-{},help_bytes=1}}", u64::from(seed) + 1),
        3 => format!(
            "hosts = {}1{}",
            "[".repeat(1 + depth),
            "]".repeat(depth + 1)
        ),
        4 => format!("flag=[{{name='key{seed}'}}]"),
        5 => format!("operation=[{{verb='v{seed}', bad{seed}=true}}]"),
        6 => format!("refusals=[\"a{seed}\","),
        7 => format!("extra{seed} = {{ a = [1,2], b = 'x' }}"),
        8 => format!("hosts = [\"{seed}\", , ]"),
        9 => format!("operation=[{{args=[{{min='v{seed}'}}]}}]"),
        10 => format!("hosts=['{seed}']\nhosts=[]"),
        11 => format!("hosts=['''é\n{seed}''']"),
        12 => format!("budget={{verbs={seed}, help_bytes=false}}"),
        13 => format!("flag=[{{name='x',help={seed}}}]"),
        14 => format!("hosts = {}{}", "[".repeat(depth + 1), "]".repeat(depth)),
        _ => {
            let mut doc = format!("{prefix}hosts = [\"x{seed}").into_bytes();
            doc.push((i >> 4) as u8);
            doc.extend(b"\"]");
            return doc;
        }
    };
    (prefix + &raw).into_bytes()
}

fn json(seed: u32, i: u32) -> Vec<u8> {
    let depth = if i % 1024 == 0 {
        127 + (i / 1024 % 2) as usize
    } else {
        (seed % 7) as usize
    };
    let mut s = format!(
        "{}{}",
        " \t\n".repeat((seed % 4) as usize),
        "[".repeat(depth)
    )
    .into_bytes();
    let token = match i % 16 {
        0 => format!("{seed}"),
        1 => format!(r#"{{"a":{seed},"é":[null,true,"\u0000"],"a":false}}"#),
        2 => format!(r#""s{seed}\q""#),
        3 => format!("{seed}e9999"),
        4 => format!("{{\"x{seed}\":\n"),
        5 => format!("[{seed},]"),
        6 => format!(r#"{{"x{seed}" true}}"#),
        7 => format!("{seed}.23e-2"),
        8 => format!("\"{seed}\n\""),
        9 => format!("\"x{seed}"),
        10 => format!(r#""s{seed}\uD800""#),
        11 => format!("[{seed} 1]"),
        12 => format!("{{{seed}:false}}"),
        13 => format!("n{seed}"),
        14 => format!("{seed}."),
        _ => {
            s.extend(format!("\"x{seed}").bytes());
            s.push((i >> 4) as u8);
            s.push(34);
            String::new()
        }
    };
    s.extend(token.bytes());
    s.extend("]".repeat(depth).bytes());
    s
}

fn word(s: &[u8], i: usize) -> usize {
    u32::from_le_bytes(s[i..i + 4].try_into().unwrap()) as usize
}

fn main() {
    let mut tape = vec![0; 65536];
    let mut bytes = vec![0; 65536];
    let mut doc = vec![0; 65536];
    let mut dst = vec![0; 65536];
    let mut failure = vec![0; 65536];
    let minimum = include_str!("minimum.toml");
    let mut seed = 7171u32;
    let mut counts = [[0u32; 2]; 3];
    let mut g = include_bytes!("grammar.bin").to_vec();
    let at = word(&g, word(&g, 4) + 4);
    let offset = g.len();
    g[at + 28..at + 32].fill(0);
    g[at + 56..at + 60].copy_from_slice(&(offset as u32).to_le_bytes());
    g[at + 60..at + 64].fill(0);
    let row = exact_cli::operation("help").unwrap();
    let mut sample = vec![];
    for depth in 79..=82 {
        let src = vec!["x"; depth].join(".") + "=1";
        let n = k::xcli_build_table(
            src.as_bytes(),
            true,
            &mut tape,
            &mut bytes,
            &mut failure,
            &mut dst,
        )
        .unwrap();
        let span = pinned::span(&src).unwrap_or(u32::MAX as usize..u32::MAX as usize);
        let (status, want) = pinned::answer(&src);
        assert!(n >= 4);
        assert_eq!(word(&dst, 0), status);
        assert_eq!(&dst[4..n as usize], want.as_bytes());
        assert_eq!(word(&failure, 12)..word(&failure, 16), span, "{src}");
    }
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let src = table(seed, i, minimum);
        let n =
            k::xcli_build_table(&src, true, &mut tape, &mut bytes, &mut failure, &mut dst).unwrap();
        assert!(n >= 4, "table {i} {src:?}: {n}");
        let code = word(&dst, 0);
        let text = std::str::from_utf8(&dst[4..n as usize]).unwrap();
        match std::str::from_utf8(&src) {
            Ok(s) => {
                let (status, want) = pinned::answer(s);
                assert_eq!((code, text), (status, want.as_str()), "table {i} {s:?}");
            }
            Err(err) => {
                assert_eq!(
                    (code, word(&failure, 12)),
                    (1, err.valid_up_to()),
                    "table {i} {src:?}"
                );
            }
        }
        counts[0][code] += 1;
        let src = json(seed, i);
        g.truncate(offset);
        g.extend((src.len() as u32).to_le_bytes());
        g.extend(&src);
        let n = k::xcli_output(&g, at as u32, &mut tape, &mut bytes, &mut doc, &mut dst).unwrap();
        match serde_json::from_slice::<Value>(&src) {
            Ok(_) => {
                assert!(n >= 0, "schema {i} {src:?}: {n}");
                // OpSpec requires a static spelling. Retain successful strings
                // for this short-lived oracle process only.
                let op = OpSpec {
                    output: String::from_utf8(src.clone()).unwrap().leak(),
                    refused: None,
                    target: None,
                    ..*row
                };
                let want = schema::output(&op).to_string();
                assert_eq!(
                    std::str::from_utf8(&dst[..n as usize]).unwrap(),
                    want,
                    "schema {i} {src:?}"
                );
                counts[1][0] += 1;
            }
            Err(e) => {
                assert_eq!(n, -2, "schema {i} {src:?}");
                let m = k::xcli_schema_error(
                    &g,
                    at as u32,
                    &mut tape,
                    &mut bytes,
                    &mut failure,
                    &mut dst,
                )
                .unwrap();
                assert!(m > 0, "schema {i} {src:?}: {m}");
                let want = format!("the output of `help` is not JSON: {e}");
                assert_eq!(
                    std::str::from_utf8(&dst[..m as usize]).unwrap(),
                    want,
                    "schema {i} {src:?}"
                );
                counts[1][1] += 1;
            }
        }
        sample.clear();
        sample.extend_from_slice(&seed.to_le_bytes());
        sample.extend_from_slice(&i.to_be_bytes());
        sample.truncate((i % 9) as usize);
        let n = k::xcli_git_text(&sample, &mut dst).unwrap();
        let want = String::from_utf8_lossy(&sample);
        assert_eq!(&dst[..n as usize], want.as_bytes(), "git {i} {sample:?}");
        counts[2][usize::from(std::str::from_utf8(&sample).is_err())] += 1;
    }
    println!("{}", serde_json::to_string(&counts).unwrap());
}
