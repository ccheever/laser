"""Inject early returns into a disposable adapter, then restore and retest it."""
import os
from pathlib import Path
import subprocess
import resource

resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
s = Path(os.environ["TMPDIR"])
overlay = s / "overlay"
root = overlay / "filesystem/src"
cargo = ["cargo", "test", "--offline", "--locked", "-p", "exact-filesystem"]
source = {p: p.read_text() for p in (root/"lib.rs", root/"host.rs", root/"cli.rs")}


def inject(filename, old, new):
    p = root / filename
    assert source[p].count(old) == 1, old
    p.write_text(source[p].replace(old, new))


try:
    inject("lib.rs", "let mut failure = None;", '''
        if std::env::var("SKIP_BODY").ok() == Some(self.op.to_string()) {
            eprintln!("bypassing K");
            return Err(io::Error::other("skipped fs_api"));
        }
        let mut failure = None;''')
    inject("host.rs", "let q = run(", '''
        if std::env::var("SKIP_BODY").as_deref() == Ok("step") {
            eprintln!("bypassing K");
            return Err(io::Error::other("skipped fs_step"));
        }
        let q = run(''')
    inject("cli.rs", "let reads = ", "let reads = std::env::var_os(\"SKIP_MODE\").is_none() && ")
    env = dict(os.environ, API_RECORD=str(s/"skipped.json"))
    subprocess.run(cargo + ["--no-run"], cwd=overlay, check=True, env=env)
    rejected = []
    for op in list(range(1, 21)) + ["step"]:
        log = s / f"skip-{op}.log"
        with log.open("w") as f:
            private = {
                15: "retained_completion_counts_require_the_last_successful_holder",
                16: "replaced_lock_and_head_are_refused_before_commit",
                17: "replaced_lock_and_head_are_refused_before_commit",
                18: "replaced_lock_and_head_are_refused_before_commit",
                19: "a_copy_into_its_own_source_copies_what_the_source_held",
                "step": "resident_reader_reopens_roots_and_refuses_mutations",
            }
            test = ["--bin", "exact-filesystem", private[op]] if op in private else ["--test", "probes"]
            p = subprocess.run(cargo + test + ["--", "--nocapture"], cwd=overlay,
                               env=dict(env, SKIP_BODY=str(op)), stdout=f, stderr=subprocess.STDOUT)
        output = log.read_text(errors="replace")
        if not p.returncode or "bypassing K" not in output:
            raise SystemExit(f"unconfirmed bypass {op} in {log}")
        rejected.append(str(op))
        print("rejected bypass", op, flush=True)
    subprocess.run(["cargo", "build", "--offline", "--locked", "-p", "exact-filesystem"],
                   cwd=overlay, check=True)
    cmd = [Path(os.environ["CARGO_TARGET_DIR"])/"debug/exact-filesystem", "--serve-reads"]
    wire = b'{"op":"list"}\n' * 2
    expected = subprocess.run([s/"rust-filesystem", "--serve-reads"], input=wire, capture_output=True)
    for skip in [False, True]:
        p = subprocess.run(cmd, input=wire, capture_output=True, env=dict(env, SKIP_MODE="1") if skip else env)
        assert ((p.returncode, p.stdout, p.stderr) != (expected.returncode, expected.stdout, expected.stderr)) == skip
    rejected.append("mode")
    # Repeat the audit substitution. All answers and Rust tests must still
    # pass. Only the missing completed call may reject this copy.
    for path, body in source.items():
        path.write_text(body)
    stock = (Path(os.environ["RUST_TREE"])/"filesystem/src/lib.rs").read_text()
    def visitor(body):
        start = body.index("    pub fn visit_files(")
        end = body.index("\n    }", start)
        return body[start:end+6]
    inject("lib.rs", visitor(source[root/"lib.rs"]), visitor(stock))
    entries = s/"substitution.bin"
    entries.unlink(missing_ok=True)
    env.update(FS_WITNESS=str(entries))
    record = Path(env["API_RECORD"])
    record.unlink(missing_ok=True)
    subprocess.run(cargo + ["--", "--test-threads=2"], cwd=overlay, check=True, env=env)
    assert record.read_bytes() == (s/"stock-api.json").read_bytes()
    subprocess.run(cmd, input=b"", check=True, env=env)
    def malformed():
        actual = subprocess.run(cmd, input=b"[", capture_output=True, env=env)
        assert actual.returncode == 1 and actual.stderr == (s/"error-stock").read_bytes()
    malformed()
    gate = subprocess.run(["python3", "oracle/witness.py"], capture_output=True, env=env)
    assert gate.returncode == 1 and gate.stderr.strip() == b"missing K entries [14]", gate
    rejected.append("stock visitor")
    print("rejected stock visitor with identical answers")
    # Round two: do execute K, discard its result and callbacks, and
    # serve the public caller from stock Rust. Entry 14 is present.
    original = visitor(source[root/"lib.rs"])
    dummy = original[original.index("        self.call"):original.index("            .dispatch")]
    dummy = "        let _ = " + dummy.strip() + ".dispatch(&mut Session::default(), &mut |_, _| Ok(()));"
    forged = visitor(stock).replace("        for leaf", dummy + "\n        for leaf", 1)
    assert dummy in forged
    inject("lib.rs", original, forged)
    entries.unlink()
    record.unlink()
    subprocess.run(cargo + ["--", "--test-threads=2"], cwd=overlay, check=True, env=env)
    assert record.read_bytes() == (s/"stock-api.json").read_bytes()
    subprocess.run(cmd, input=b"", check=True, env=env)
    malformed()
    gate = subprocess.run(["python3", "oracle/witness.py"], capture_output=True, env=env)
    assert gate.returncode == 1 and b"26 K entries observed" in gate.stdout, gate
    assert b"visitor ignored K output" in gate.stderr and b"probe/source source" in gate.stderr, gate
    rejected.append("discarded K visitor")
    print("rejected discarded K answer despite all 26 entries and matching API trace")
    # Restore the visitor. A second substitution uses Rust's equivalent
    # name limit, the old host log and stock serde_json on the probe.
    inject("lib.rs", 'host::ffi::fs_directory_bound(limit as u64).expect("K name limit")',
           "limit.try_into().unwrap_or(u32::MAX)")
    host = source[root/"host.rs"]
    start = host.index("        log.resize(")
    end = host.index("        if next.op", start)
    old = host[start:end]
    substitute = host.replace(old, '''        log.extend_from_slice(&row);
        let next = ffi::fs_pump(&q, row[0] as u32, row[1] as u32, bytes).unwrap();
''')
    start = substitute.index("    let mut buf = vec![0; 256];")
    end = substitute.index("\n}", start)
    substitute = substitute[:start] + '''
    if q.err == 10002 {
        return serde_json::from_slice::<serde_json::Value>(b"[").unwrap_err().into();
    }
    io::Error::other(std::str::from_utf8(message).unwrap().to_owned())
''' + substitute[end:]
    capacity = 'ffi::fs_capacity(bytes.len() as u32, q.a).expect("K capacity")'
    assert substitute.count(capacity) == 1
    substitute = substitute.replace(capacity, """{
            let old = bytes.len() as u32;
            let increment = if old >= 67108864 { old / 4 } else { old };
            old.saturating_add(increment).max(q.a)
        }""")
    (root/"host.rs").write_text(substitute)
    entries.unlink()
    record.unlink()
    subprocess.run(cargo + ["--", "--test-threads=2"], cwd=overlay, check=True, env=env)
    assert record.read_bytes() == (s/"stock-api.json").read_bytes()
    subprocess.run(cmd, input=b"", check=True, env=env)
    malformed()
    gate = subprocess.run(["python3", "oracle/witness.py"], capture_output=True, env=env)
    assert gate.returncode == 1 and gate.stderr.strip() == b"missing K entries [23, 24, 25, 26]", gate
    rejected.extend(["bound", "completion", "terminal", "capacity"])
    print(len(rejected), "adapter bypasses rejected")
finally:
    for path, body in source.items():
        path.write_text(body)
