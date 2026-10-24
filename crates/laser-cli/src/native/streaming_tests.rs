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
struct Fifo(std::path::PathBuf);
impl Fifo {
    fn new(path: std::path::PathBuf) -> Self {
        let _ = fs::remove_file(&path);
        assert!(
            Command::new("mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        Self(path)
    }
}
impl Drop for Fifo {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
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
        ("..", "up"),
    ] {
        let link = data.join(name);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(target, link).unwrap();
    }
    let _fifo = Fifo::new(data.join("fifo"));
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

#[test]
fn streaming_aggregate_transfers_trap_before_reentering_callee() {
    for (label, ty, value, finish) in [
        (
            "enum",
            "Input",
            "Input.File(dir.open_read(\"empty\").unwrap())",
            "match file { Input.File(f) => f.close(), Input.Empty => {} }",
        ),
        (
            "enum-empty",
            "Input",
            "Input.Empty",
            "match file { Input.File(f) => f.close(), Input.Empty => {} }",
        ),
        (
            "result",
            "Result<ReadFile, FsError>",
            "dir.open_read(\"empty\")",
            "match file { Ok(f) => f.close(), Err(_) => {} }",
        ),
        (
            "option",
            "Option<ReadFile>",
            "dir.open_read(\"empty\").ok()",
            "match file { Some(f) => f.close(), None => {} }",
        ),
        (
            "none",
            "Option<ReadFile>",
            "None",
            "match file { Some(f) => f.close(), None => {} }",
        ),
        (
            "error",
            "Result<ReadFile, FsError>",
            "dir.open_read(\"missing\")",
            "match file { Ok(f) => f.close(), Err(_) => {} }",
        ),
        (
            "nested",
            "Result<Option<ReadFile>, FsError>",
            "Ok(dir.open_read(\"empty\").ok())",
            "match file { Ok(Some(f)) => f.close(), Ok(None) => {}, Err(_) => {} }",
        ),
    ] {
        let path = scratch(&format!("aggregate-{label}"));
        fs::write(path.join("empty"), b"").unwrap();
        let text = format!(
            r#"
enum Input {{ File(ReadFile), Empty }}
fn finish(caps: Caps, own file: {ty}) {{
  caps.console.print("finish\n")
  {finish}
}}
fn main(caps: Caps) {{
  let dir = caps.fs.read_dir("{}").unwrap()
  let r: {ty} = {value}
  loop {{ finish(caps, r) }}
}}
"#,
            path.display()
        );
        let c = compile(&text, &path);
        let mut diags = laser_core::diag::Diagnostics::new();
        let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
        assert_eq!(pilot.status, "trap", "{label}: {:?}", diags.items);
        assert_eq!(pilot.stdout, "finish\n");
        assert!(diags.items.iter().any(|d| d.code == "E_USE_AFTER_MOVE"));
        for emitter in [Emitter::C, Emitter::Rust] {
            let out = path.join(emitter.name());
            let b = build(&c, emitter, &out);
            let output = Command::new(&b.binary).output().unwrap();
            assert_eq!(
                output.status.code(),
                Some(101),
                "{label}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.stdout, b"finish\n", "{label}");
            assert!(String::from_utf8_lossy(&output.stderr).contains("E_USE_AFTER_MOVE"));
            if emitter == Emitter::C {
                sanitized(&b, &out, b"finish\n", true);
            }
        }
    }
}

#[test]
fn streaming_descriptor_edges_and_sanitizers() {
    let path = scratch("edges");
    fs::write(path.join("mutable"), b"one").unwrap();
    let _fifo = Fifo::new(path.join("fifo"));
    let c = compile("fn main(caps: Caps) {}", &path);
    let mut b = build(&c, Emitter::C, &path.join("c"));
    let mut source = fs::read_to_string(&b.source).unwrap();
    source.truncate(source.rfind("int main(").unwrap());
    source.push_str(include_str!("../../../../tests/native/streaming_edges.c"));
    // The runtime fixture uses argv; the sanitizer helper normally runs without args.
    source = source.replace(
        "lsr_buf root = lsr_buf_lit(argv[1], strlen(argv[1]));",
        &format!(
            "lsr_buf root = lsr_buf_lit(\"{}\", {});",
            path.display(),
            path.to_str().unwrap().len()
        ),
    );
    let src = path.join("edges.c");
    fs::write(&src, source).unwrap();
    b.source = src;
    sanitized(&b, &path, b"edges\n", false);
}

#[test]
fn streaming_reuses_caller_storage_on_every_executor() {
    let path = scratch("reuse");
    fs::write(path.join("lines"), b"a\r\n\nbcd\n\0\xff\rZ").unwrap();
    let mut long = vec![b'x'; 1048576];
    long.push(b'\n');
    long.extend(vec![b'x'; 1048577]);
    long.extend(b"\nafter");
    fs::write(path.join("long"), long).unwrap();
    let text = include_str!("../../../../tests/native/streaming_reuse.lsr")
        .replace("/__stream_root__", path.to_str().unwrap());
    let c = compile(&text, &path);
    let mut diags = laser_core::diag::Diagnostics::new();
    let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(pilot.status, "ok", "{:?}", diags.items);
    assert_eq!(pilot.stdout, "reuse\n");
    for emitter in [Emitter::C, Emitter::Rust] {
        let out = path.join(emitter.name());
        let b = build(&c, emitter, &out);
        let output = Command::new(&b.binary).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"reuse\n");
        if emitter == Emitter::C {
            sanitized(&b, &out, b"reuse\n", false);
        }
    }
}

#[test]
fn streaming_rust_append_and_read64_budget() {
    let path = scratch("rust-edges");
    fs::write(path.join("mutable"), b"one").unwrap();
    fs::write(path.join("budget"), vec![b'x'; 64 * 1024 * 1024]).unwrap();
    let _fifo = Fifo::new(path.join("fifo"));
    let c = compile("fn main(caps: Caps) {}", &path);
    let b = build(&c, Emitter::Rust, &path.join("rust"));
    let mut source = fs::read_to_string(&b.source).unwrap();
    source.truncate(source.rfind("fn main()").unwrap());
    source.push_str(
        &include_str!("../../../../tests/native/streaming_edges.rs")
            .replace("/__stream_root__", path.to_str().unwrap()),
    );
    fs::write(&b.source, source).unwrap();
    let output = Command::new("rustc")
        .args(["--edition=2021", "-O"])
        .arg(&b.source)
        .arg("-o")
        .arg(&b.binary)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = Command::new(&b.binary).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"edges\n");
    eprintln!("{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn streaming_line_into_allocation_budget() {
    let path = scratch("allocations");
    fs::write(path.join("many"), b"x\n".repeat(100000)).unwrap();
    let text = include_str!("../../../../tests/native/streaming_allocations.lsr")
        .replace("/__stream_root__", path.to_str().unwrap());
    let c = compile(&text, &path);
    for emitter in [Emitter::C, Emitter::Rust] {
        let b = build(&c, emitter, &path.join(emitter.name()));
        let mut source = fs::read_to_string(&b.source).unwrap();
        if emitter == Emitter::C {
            source.insert_str(0, "#define LSR_COUNT_ALLOC 1\n");
            source = source.replace(
                "    fflush(stdout);\n    return 0;",
                "    printf(\"%llu\\n\", (unsigned long long)lsr_alloc_count);\n    return 0;",
            );
        } else {
            source.push_str(r#"
struct Counter;
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
unsafe impl std::alloc::GlobalAlloc for Counter {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 { COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); std::alloc::System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) { std::alloc::System.dealloc(p,l) }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, n: usize) -> *mut u8 { COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); std::alloc::System.realloc(p,l,n) }
}
#[global_allocator] static ALLOC: Counter = Counter;
"#);
            let start = source.rfind("fn main()").unwrap();
            let end = start + source[start..].find('}').unwrap();
            source.insert_str(
                end,
                "println!(\"{}\", COUNT.load(std::sync::atomic::Ordering::Relaxed));",
            );
        }
        fs::write(&b.source, source).unwrap();
        let mut cmd = if emitter == Emitter::C {
            let mut c = Command::new("cc");
            c.args(["-std=c11", "-O2", "-w"]);
            c
        } else {
            let mut c = Command::new("rustc");
            c.args(["--edition=2021", "-O"]);
            c
        };
        cmd.arg(&b.source).arg("-o").arg(&b.binary);
        if emitter == Emitter::C {
            cmd.arg("-lm");
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let output = Command::new(&b.binary).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let count: usize = String::from_utf8(output.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        eprintln!("{} allocations: {count}", emitter.name());
        assert!(
            count < 128,
            "{} allocated {count} times for reusable lines",
            emitter.name()
        );
        if emitter == Emitter::C {
            sanitized(
                &b,
                b.source.parent().unwrap(),
                format!("{count}\n").as_bytes(),
                false,
            );
        }
    }
}

#[test]
fn streaming_refill_conflicts_with_live_list_view() {
    let path = scratch("view-conflict");
    fs::write(path.join("lines"), b"x\n").unwrap();
    let text = format!(
        r#"
fn main(caps: Caps) {{
  let mut file = caps.fs.read_dir("{}").unwrap().open_read("lines").unwrap()
  let mut buf: List<u8> = [42]
  let view = buf.view()
  let _ = file.read_line_into(buf)
  assert view[0] == 42
  file.close()
}}
"#,
        path.display()
    );
    let c = compile(&text, &path);
    let mut diags = laser_core::diag::Diagnostics::new();
    let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(pilot.status, "trap");
    assert!(diags.items.iter().any(|d| d.code == "E_ACCESS_CONFLICT"));
    for emitter in [Emitter::C, Emitter::Rust] {
        let out = path.join(emitter.name());
        let b = build(&c, emitter, &out);
        let output = Command::new(&b.binary).output().unwrap();
        assert_eq!(output.status.code(), Some(101));
        assert!(String::from_utf8_lossy(&output.stderr).contains("E_ACCESS_CONFLICT"));
        if emitter == Emitter::C {
            sanitized(&b, &out, b"", true);
        }
    }
}
