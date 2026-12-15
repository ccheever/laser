use crate::{original_child as original, replay::Reached};
use serde_json::json;
use std::fs;
#[allow(dead_code)]
mod k {
    include!(concat!(env!("VFY_BUILD"), "/child.rs"));
}

fn inputs(src: &str, path: &str) {
    let expected = original::Journal::from_env();
    let got = k::Journal::parse(src);
    let (mut kind, mut key, mut value, mut items) = (
        if src.is_empty() { 0 } else { 1 },
        0,
        String::new(),
        String::new(),
    );
    match expected {
        Ok(want) => {
            let got = got.unwrap();
            assert_eq!(want.panicked(path), got.panicked(path));
            if let Some(v) = want.panicked(path) {
                kind = 2;
                value = v.clone();
            }
            if let Some(r) = want.ended(path) {
                kind = 3;
                key = r.key;
                value = r.checkpoint.clone();
                items = r.inputs.join("\x1f");
                let g = got.ended(path).unwrap();
                assert_eq!(
                    (r.key, &r.checkpoint, &r.inputs),
                    (g.key, &g.checkpoint, &g.inputs)
                );
            } else {
                assert!(got.ended(path).is_none())
            }
        }
        Err(why) => {
            assert_eq!(got.err(), Some(why.clone()));
            kind = 4;
            value = why;
        }
    }
    println!("{}", json!(["parse", src, kind, path, key, value, items]));
}
fn classify(data: &str, printed: &str, at: &std::path::Path) {
    fs::write(at, data).unwrap();
    let noted = original::oracle_note(at, printed).unwrap();
    let content = fs::read_to_string(at).unwrap();
    let want = if noted {
        content[data.len()..].strip_suffix('\n').unwrap()
    } else {
        ""
    };
    assert_eq!(k::note(data, printed), want);
    println!("{}", json!(["note", data, printed, want]));
}
fn generated() {
    let mut seed = 4137u64;
    let mut row = [0; 10];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = match seed % 8 {
            0 => "+".into(),
            1 => "-1".into(),
            2 => format!("+{seed}"),
            3 => "18446744073709551616".into(),
            4 => "".into(),
            _ => seed.to_string(),
        };
        let mut line = match (seed >> 16) % 4 {
            0 => format!("panicked\t{seed}\tmessage"),
            1 => format!("ended\tα\t{key}\t\t"),
            2 => format!("ended\t\t{key}\tc\ta\x1fb"),
            _ => format!("fork\t{seed}"),
        };
        if seed & 64 != 0 {
            line.push('\t');
        }
        if seed & 128 != 0 {
            line += "\r";
        }
        if seed & 256 != 0 {
            line += "\n";
        }
        let raw = line.lines().next().unwrap();
        let fields = raw.split('\t').collect::<Vec<_>>();
        let op = vfy::vfy_journal(line.as_bytes(), 0, &mut row).unwrap();
        let range = |a: usize, b: usize| &line[row[a] as usize..row[b] as usize];
        assert_eq!(range(1, 2), raw);
        assert_eq!(row[0], line.len() as u64);
        match fields.as_slice() {
            ["panicked", path, msg] => {
                assert_eq!(op, 2);
                assert_eq!((range(3, 4), range(5, 2)), (*path, *msg));
            }
            ["ended", path, key, cp, args] => match key.parse::<u64>() {
                Ok(n) => {
                    assert_eq!(op, 3);
                    assert_eq!(
                        (range(3, 4), row[6], range(7, 8), range(9, 2)),
                        (*path, n, *cp, *args)
                    );
                }
                Err(_) => assert_eq!(op, 4),
            },
            _ => assert_eq!(op, 1),
        }
        let log = format!(
            "head panicked at {i}:\r\n\u{2002}{seed}\n{}\n{}note: x",
            if seed & 1024 == 0 {
                "panicked at y:"
            } else {
                "x"
            },
            if seed & 512 == 0 { "\t" } else { "" }
        );
        let message = original::oracle_message(&log).replace(['\t', '\r', '\n', '\x1f'], " ");
        assert_eq!(
            k::note("fork\tx\n", &log),
            format!("panicked\tx\t{message}")
        );
    }
    eprintln!("journal 1000000 messages 1000000");
}
pub fn run() {
    subprocess();
    std::env::remove_var(original::JOURNAL);
    let empty = k::Journal::from_env().unwrap();
    empty.done();
    assert!(empty.ended("x").is_none());
    let dir = crate::replay::fresh().unwrap();
    let at = dir.join("journal");
    assert_eq!(original::JOURNAL, k::JOURNAL);
    std::env::set_var(original::JOURNAL, &dir);
    let err = original::Journal::from_env().err().unwrap();
    assert_eq!(k::Journal::from_env().err().unwrap(), err);
    std::env::set_var(original::JOURNAL, &at);
    let fresh = k::Journal::from_env().unwrap();
    assert!(at.exists());
    drop(fresh);
    fs::write(&at, [255]).unwrap();
    assert!(original::Journal::from_env().is_ok());
    assert!(k::Journal::from_env().is_ok());
    fs::write(&at, "ended\tx\tbad\t\t").unwrap();
    assert_eq!(
        original::Journal::from_env().err().unwrap(),
        k::Journal::from_env().err().unwrap()
    );
    std::env::set_var(original::JOURNAL, &at);
    for src in [
        "",
        "\n",
        "\r\n",
        "a",
        "\t",
        "panicked\tx\ty",
        "panicked\tx\tlast\r\n",
        "panicked\tx\ty\t",
        "panicked\tx",
        "ended\tx\t1\t2",
        "ended\tx\t0\t\t",
        "ended\tx\t+7\t1.ab\topen /\x1fback\n",
        "ended\tx\t18446744073709551615\tc\t\x1f\x1f\r\n",
        "ended\tx\t18446744073709551616\tc\ta",
        "ended\tx\t-1\t\t",
        "ended\tx\t\t\t",
        "ended\tx\t1\t2\t3\t4",
        "ended\tx\t1\t2\t3\r",
    ] {
        fs::write(&at, src).unwrap();
        inputs(src, "x");
    }
    fs::write(
        &at,
        "panicked\tx\told\npanicked\tx\tnew\npanicked\ty\tother\nended\tx\t9\tcheck\ta\x1fb\n",
    )
    .unwrap();
    let r = original::Journal::from_env().unwrap();
    let got = k::Journal::from_env().unwrap();
    for p in ["x", "y", "z"] {
        assert_eq!(r.panicked(p), got.panicked(p));
    }
    assert_eq!(r.ended("x").unwrap().inputs, got.ended("x").unwrap().inputs);
    let path = "x\t\r\n\x1fβ";
    let reached = Reached {
        key: u64::MAX,
        checkpoint: "c".into(),
        inputs: vec!["".into(), "b".into()],
    };
    fs::write(&at, "").unwrap();
    r.fork(path);
    r.done();
    r.reached(path, &reached);
    let lines = fs::read_to_string(&at).unwrap();
    fs::write(&at, "").unwrap();
    got.fork(path);
    got.done();
    got.reached(path, &reached);
    assert_eq!(fs::read_to_string(&at).unwrap(), lines);
    let mut it = lines.lines();
    println!("{}", json!(["record", 1, path, 0, "", it.next().unwrap()]));
    println!("{}", json!(["record", 2, "", 0, "", it.next().unwrap()]));
    println!(
        "{}",
        json!([
            "record",
            3,
            path,
            reached.key,
            "c",
            it.next().unwrap().strip_suffix("\x1fb").unwrap()
        ])
    );
    println!("{}", json!(["record", 4, "", 0, "", ""]));
    println!("{}", json!(["record", 4, "b", 1, "", "\x1fb"]));
    let printed="thread '<unnamed>' panicked at session/verify/src/seed.rs:24:25:\nrouter URL is refused: the location table refuses it\nnote: run with `RUST_BACKTRACE=1`\n";
    for data in [
        "",
        "x",
        "x\n",
        "\n",
        "\r\n",
        "fork",
        "fork\t",
        "fork\tx\r\n",
        "fork\tx\n\n",
        "fork\topen /\ndone\nfork\topen /items/1; press node 26\n",
        "fork\topen /\ndone\n",
        "reached\t",
        "reached\tx\t1\tc\targs\n",
    ] {
        classify(data, printed, &at);
    }
    classify(
        "fork\topen /\ndone\nreached\topen /; back\t7\t1.ab\topen /\x1fback\n",
        "",
        &at,
    );
    for msg in [
        "",
        "panicked at ",
        "panicked at z:\n",
        "panicked at z:\n\t\r\n",
        "panicked at z:\n a\n b\nnote: abc",
        "panicked at z:\n a\r\n b",
        "panicked at z:\na\npanicked at w:\nlast\x1fx\tß\u{2029}",
        "panicked at z:\n\n\n x\r\n\n\n",
        "panicked at z:\nnote:",
        "panicked at z:\nnote",
    ] {
        classify("fork\tx\n", msg, &at);
    }
    let mut run = [0];
    for i in 0..=11 {
        assert_eq!(vfy::vfy_child(i, true, b"ready", &mut run).unwrap(), i + 1);
    }
    let mut name = [0; 64];
    let len = vfy::vfy_child_text(3, run[0], b"", b"", b"", &mut name).unwrap();
    assert_eq!(&name[..len as usize], b"session-1");
    std::env::remove_var(original::JOURNAL);
    fs::remove_dir_all(dir).unwrap();
    generated();
}

// This binary is its own local child. Simulate the two ends of a
// broken walk with the same stdio and filesystem interface as the CLI.
pub fn child() {
    let at = std::path::PathBuf::from(std::env::var_os(k::JOURNAL).unwrap());
    if !at.exists() {
        fs::write(&at, "fork\topen /\n").unwrap();
        eprintln!("panicked at fixture:\nfirst child failed");
        println!("failed");
    } else {
        let prior = fs::read_to_string(&at).unwrap();
        assert_eq!(
            prior,
            "fork\topen /\npanicked\topen /\tfirst child failed\n"
        );
        fs::write(&at, format!("{prior}done\n")).unwrap();
        eprintln!("second child failed");
        println!("  stopped  ");
    }
}
fn subprocess() {
    let path = std::path::Path::new("fixture");
    let dir = std::env::temp_dir().join(format!("vfy-child-{}", std::process::id()));
    let original = original::served(path, None, None, None).err().unwrap();
    assert!(original.contains("the child session said `stopped`"));
    assert!(original.contains("second child failed"));
    assert!(dir.join("session-2").is_dir());
    fs::remove_dir_all(&dir).unwrap();
    let got = k::served(path, None, None, None).err().unwrap();
    assert_eq!(got, original);
    assert!(dir.join("session-2").is_dir());
    fs::remove_dir_all(dir).unwrap();
}

pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let dir = crate::replay::fresh().unwrap();
    let at = dir.join("journal");
    let mut data = String::new();
    for i in 0..32 {
        data += &format!(
            "panicked\topen /{i}\trefusal {i}\nended\topen /{i}\t{i}\tcp\topen /{i}\x1fback\n"
        );
    }
    fs::write(&at, &data).unwrap();
    std::env::set_var(original::JOURNAL, &at);
    let a = original::Journal::from_env().unwrap();
    let b = k::Journal::from_env().unwrap();
    assert_eq!(a.panicked("open /2"), b.panicked("open /2"));
    assert_eq!(
        a.ended("open /24").unwrap().key,
        b.ended("open /24").unwrap().key
    );
    eprintln!(
        "journal inline_k={} inline_rust={} file_bytes={} k_row_bytes=80 records=64",
        std::mem::size_of_val(&b),
        std::mem::size_of_val(&a),
        data.len()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..128 {
            if laser {
                let j = k::Journal::from_env().unwrap();
                black_box(j.panicked("open /2"));
                black_box(j.ended("open /24"));
            } else {
                let j = original::Journal::from_env().unwrap();
                black_box(j.panicked("open /2"));
                black_box(j.ended("open /24"));
            }
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("journal {r} {k} {}", measure(false));
    }
    std::env::remove_var(original::JOURNAL);
    fs::remove_dir_all(dir).unwrap()
}
