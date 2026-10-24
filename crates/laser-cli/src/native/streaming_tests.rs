//! @ref LLP 0007#build-8-streaming-input--2026-10-24 — P67: host lockstep plus sanitizer evidence
use super::*;
use std::{fs, process::Command};

fn scratch(label: &str) -> std::path::PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("stream-{label}-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path.canonicalize().unwrap()
}
fn compile(text: &str, path: &Path) -> Compilation {
    fs::write(
        path.join("package.json"),
        r#"{"name":"stream","laser":{"edition":"2026","profile":"systems"}}"#,
    )
    .unwrap();
    fs::write(path.join("main.lsr"), text).unwrap();
    let c = load(path.to_str().unwrap()).unwrap();
    assert_eq!(c.errors(), 0, "{:?} {:?}", c.parse_diags, c.check_diags);
    c
}
fn build(c: &Compilation, emitter: Emitter, path: &Path) -> Built {
    fs::create_dir_all(path).unwrap();
    match laser_native::build(
        &c.files,
        c.tables.as_ref().unwrap(),
        emitter,
        Mode::Main,
        path,
    ) {
        Ok(b) => b,
        Err(BuildError::Unsupported(u)) => panic!("{u:?}"),
        Err(BuildError::Toolchain(t)) => panic!("{t}"),
    }
}
fn sanitized(b: &Built, path: &Path, expected: &[u8], trap: bool) {
    let binary = path.join("sanitized");
    let output = Command::new("cc")
        .args([
            "-std=c11",
            "-O1",
            "-g",
            "-w",
            "-fsanitize=address,undefined",
            "-fno-omit-frame-pointer",
            "-fno-sanitize-recover=all",
        ])
        .arg(&b.source)
        .arg("-lm")
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Darwin has no LeakSanitizer; ASan and UBSan still check every executed access.
    let output = Command::new(binary)
        .env("ASAN_OPTIONS", "detect_leaks=0")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(if trap { 101 } else { 0 }),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, expected);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        !err.contains("Sanitizer") && !err.contains("runtime error:"),
        "{err}"
    );
}

#[test]
fn streaming_host_lockstep_and_sanitizers() {
    let path = scratch("lockstep");
    let data = path.join("target/data");
    fs::create_dir_all(&data).unwrap();
    fs::write(data.join("lines"), b"a\r\n\nbcd\n\0\xff\rZ").unwrap();
    fs::write(data.join("empty"), b"").unwrap();
    fs::write(data.join("lf"), b"\n").unwrap();
    let mut long = vec![b'x'; 1048576];
    long.push(b'\n');
    long.extend(vec![b'x'; 1048577]);
    long.extend(b"\nafter");
    fs::write(data.join("long"), long).unwrap();
    fs::write(data.join("limit-eof"), vec![b'x'; 1048576]).unwrap();
    fs::write(data.join("long-eof"), vec![b'x'; 1048577]).unwrap();
    fs::write(path.join("target/outside"), b"outside").unwrap();
    fs::create_dir_all(path.join("target/outside-dir")).unwrap();
    fs::write(path.join("target/outside-dir/secret"), b"outside").unwrap();
    for (target, name) in [
        ("lines", "link"),
        ("../outside", "escape"),
        ("../outside-dir", "escape-dir"),
    ] {
        let link = data.join(name);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(target, link).unwrap();
    }
    let text = include_str!("../../../../tests/native/streaming.lsr")
        .replace("/__stream_root__", data.to_str().unwrap());
    let c = compile(&text, &path);
    let mut diags = laser_core::diag::Diagnostics::new();
    let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(pilot.status, "ok", "{:?}", diags.items);
    assert_eq!(pilot.stdout, "streamed\n");
    for emitter in [Emitter::C, Emitter::Rust] {
        let out = path.join(emitter.name());
        let b = build(&c, emitter, &out);
        let output = Command::new(&b.binary).output().unwrap();
        assert!(
            output.status.success(),
            "{}: {}",
            emitter.name(),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, pilot.stdout.as_bytes());
        if emitter == Emitter::C {
            sanitized(&b, &out, pilot.stdout.as_bytes(), false);
        }
    }
}

#[test]
fn streaming_repeated_close_traps_on_every_executor() {
    let path = scratch("close");
    fs::write(path.join("empty"), b"").unwrap();
    let text = format!(
        r#"
fn main(caps: Caps) {{
  using f = caps.fs.read_dir("{}").unwrap().open_read("empty").unwrap()
  for i in 0..2 {{
    let _ = f.read_line()
    f.close()
  }}
}}
"#,
        path.display()
    );
    let c = compile(&text, &path);
    let mut diags = laser_core::diag::Diagnostics::new();
    let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(pilot.status, "trap");
    assert!(diags.items.iter().any(|d| d.code == "E_USE_AFTER_MOVE"));
    for emitter in [Emitter::C, Emitter::Rust] {
        let out = path.join(emitter.name());
        let b = build(&c, emitter, &out);
        let output = Command::new(&b.binary).output().unwrap();
        assert_eq!(output.status.code(), Some(101));
        assert!(String::from_utf8_lossy(&output.stderr).contains("E_USE_AFTER_MOVE"));
        if emitter == Emitter::C {
            sanitized(&b, &out, b"", true);
        }
    }
}

#[test]
fn streaming_transferred_owner_cannot_be_reused_in_a_loop() {
    let path = scratch("transfer");
    fs::write(path.join("empty"), b"").unwrap();
    let text = format!(
        r#"
fn finish(caps: Caps, own file: ReadFile) {{
  caps.console.print("finish\n")
  file.close()
}}
fn main(caps: Caps) {{
  using f = caps.fs.read_dir("{}").unwrap().open_read("empty").unwrap()
  for i in 0..2 {{ finish(caps, f) }}
}}
"#,
        path.display()
    );
    let c = compile(&text, &path);
    let mut diags = laser_core::diag::Diagnostics::new();
    let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(pilot.status, "trap");
    assert_eq!(pilot.stdout, "finish\n");
    assert!(diags.items.iter().any(|d| d.code == "E_USE_AFTER_MOVE"));
    for emitter in [Emitter::C, Emitter::Rust] {
        let out = path.join(emitter.name());
        let b = build(&c, emitter, &out);
        let output = Command::new(&b.binary).output().unwrap();
        assert_eq!(output.status.code(), Some(101));
        assert_eq!(output.stdout, b"finish\n");
        assert!(String::from_utf8_lossy(&output.stderr).contains("E_USE_AFTER_MOVE"));
        if emitter == Emitter::C {
            sanitized(&b, &out, b"finish\n", true);
        }
    }
}
