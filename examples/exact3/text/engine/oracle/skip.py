"""Fault each integrated entry before native dispatch in a separate test build."""
from pathlib import Path
import json
import os
import re
import shutil
from run import commands, compiler_pin, groups, here, oracle, pin, run, rust_pin, scratch
from integrate import stage, flags_for

result = here / "skips.json"
result.write_text('{"ok":false}\n')
directory = scratch / "faults"
if directory.exists():
    shutil.rmtree(directory)
directory.mkdir()
rustc = run("rustc", "--version").strip()
assert rustc.startswith("rustc 1.100.1 ")
required = set()
for group in ["core", "flow", *groups.sections()]:
    manifest = here/group/"oracle/native.txt"
    if manifest.exists():
        required.update(manifest.read_text().split())
assert required
binding = (scratch/"generated_abi/engine.rs").read_text()
for name in sorted(required):
    # Record the first test to reach each entry. On a fresh rerun refuse just
    # its first call so that unwinding can still use native release operations.
    code = '''
    static FIRST: std::sync::Once = std::sync::Once::new();
    let mut skip = false;
    FIRST.call_once(|| {
        if std::env::var("TE_FAULT").as_deref() == Ok("ENTRY") {
            skip = true;
            eprintln!("TE_SKIPPED ENTRY");
        } else if std::env::var_os("TE_FAULT").is_none() {
            let thread = std::thread::current();
            std::fs::write(concat!(env!("TMPDIR"), "/faults/ENTRY"),
                                    thread.name().unwrap_or("")).unwrap();
        }
    });
    if skip { return Err(LaserError::Fail(417)); }
'''.replace("ENTRY",name)
    binding, count = re.subn(r"(?m)^pub fn "+name+r"\(.*\{\n", lambda m:m[0]+code, binding)
    assert count == 1, name
# Repeat each public path with a successful native return and a corrupt
# payload. Keep valid row widths and Unicode scalars throughout.
start = binding.index("pub fn te_edge_step(")
insert = binding.index("    Ok(out_ret)", start)
binding = binding[:insert] + """
    if q.mode == 2 && q.phase == 0 && std::env::var("TE_FAULT").ok().as_deref() == Some("answer6") {
        eprintln!("TE_WRONG 6");
        q.answer ^= 1;
    }
""" + binding[insert:]
start = binding.index("pub fn te_inline_update(")
insert = binding.index("    Ok(out_ret)", start)
binding = binding[:insert] + """
    if out_ret >= (1_i64 << 32) && std::env::var("TE_FAULT").ok().as_deref() == Some("answer5") {
        eprintln!("TE_WRONG 5");
        out_ret = (out_ret & 0xffff_ffff) | (2_i64 << 32);
    }
""" + binding[insert:]
start = binding.index("pub fn te_window_step(")
insert = binding.index("    Ok(out_ret)", start)
binding = binding[:insert] + """
    if job.written > 0 && std::env::var("TE_FAULT").ok().as_deref() ==
        Some(format!("answer{}",job.mode).as_str()) {
        eprintln!("TE_WRONG {}",job.mode);
        if job.mode == 4 {
            for row in dst[..job.written as usize].chunks_exact_mut(2) {
                row[1] = 65 | ((tt_line_break_class(65).unwrap() as u64) << 21);
            }
        } else {
            dst[0] = if dst[0] == job.total { 0 } else { job.total };
        }
    }
""" + binding[insert:]
(directory/"engine.rs").write_text(binding)
run("rustc", "--crate-type=rlib", "--crate-name", "engine_k", "--edition=2021", "-O",
    "-L", "native=.", "-l", "static=generated", "faults/engine.rs", "-o", "faults/libengine_k.rlib")
dest = stage("negative")
lib = dest/"text/engine/src/lib.rs"
lib.write_bytes(lib.read_bytes()+(oracle/"call_probe.rs").read_bytes())
flags = {k:v.replace(str(scratch/"libengine_k.rlib"),str(directory/"libengine_k.rlib")) + f" -L dependency={directory}"
         for k,v in flags_for(False).items()}
env = dict(os.environ, **flags, CARGO_TARGET_DIR=str(directory/"target"), RUST_TEST_THREADS="1")
log = run("cargo", "test", "--locked", "--offline", "--no-run", "--message-format=json",
          "-p", "exact-text", "-p", "exact-text-balance", "-p", "exact-text-typeset", cwd=dest,env=env)
commands[-1] = commands[-1].replace("&& RUSTFLAGS=", "&& CARGO_TARGET_DIR=$TMPDIR/faults/target RUSTFLAGS=")
witnesses = {}
wrong = {}
corrupt = {
    1: "grapheme::tests::ascii_controls_across_chunks",
    2: "line_break",
    3: "checkpoints_resume_weak_types_and_lookahead",
    6: "te_witness_native",
    5: "an_undecorated_empty_box_does_not_split_a_shaping_run",
    4: "lb20a_word_initial_hyphen_and_lb25_currency_match_chrome",
}
for line in log.splitlines():
    if not line.startswith("{"):
        continue
    row = json.loads(line)
    if not row.get("executable") or not row.get("profile",{}).get("test"):
        continue
    exe = Path(row["executable"])
    package = Path(row["manifest_path"]).parent
    log = run(exe, cwd=package, env=env)
    commands[-1] = commands[-1].replace("&& ", "&& RUST_TEST_THREADS=1 ")
    assert "test result: ok." in log
    for mode, case in corrupt.items():
        if "test "+case+" ... ok" not in log:
            continue
        value = "answer"+str(mode)
        attempt = run(exe,"--exact",case,cwd=package,env=dict(env,TE_FAULT=value),probe=True)
        commands[-1] = commands[-1].replace("&& ", f"&& RUST_TEST_THREADS=1 TE_FAULT={value} ")
        assert attempt.returncode and f"TE_WRONG {mode}" in attempt.stdout and "test result: FAILED" in attempt.stdout, (case,attempt.stdout[-1000:])
        wrong[mode] = case
    for name in sorted(required-witnesses.keys()):
        path = directory/name
        if path.exists():
            test = path.read_text()
            witnesses[name] = (exe, package, test if "test "+test+" ... ok" in log else "")
assert wrong == corrupt, wrong
missing = required-witnesses.keys()
assert not missing, sorted(missing)
refused = {}
for name,(exe,package,test) in sorted(witnesses.items()):
    args = ["--exact",test] if test else []
    attempt = run(exe,*args,cwd=package,env=dict(env,TE_FAULT=name),probe=True)
    if not (attempt.returncode and "TE_SKIPPED "+name in attempt.stdout and "test result: FAILED" in attempt.stdout):
        print(name,attempt.returncode,attempt.stdout[-1300:],flush=True)
        raise RuntimeError("undetected early return at "+name)
    refused[name] = [package.name, test or exe.name.split("-")[0]]
    commands[-1] = commands[-1].replace("&& ", f"&& RUST_TEST_THREADS=1 TE_FAULT={name} ")
assert pin == compiler_pin()
result.write_text(json.dumps(dict(ok=True,compiler_pin=pin,rust_pin=rust_pin,rustc=rustc,
                                  commands=commands,refused=refused,wrong_answers=wrong),indent=2)+"\n")
print("early returns refused",len(refused),flush=True)
