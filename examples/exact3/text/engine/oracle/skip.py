"""Fault each integrated entry before native dispatch in a separate test build."""
from pathlib import Path
import hashlib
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
required.update((here/"itemize/oracle/supplement.txt").read_text().split())
assert required
dest = stage("negative")
binding = (scratch/"generated_abi/engine.rs").read_text()
owners = {name: (scratch/name/(name+".rs")).read_text() for name in ("te_direction","te_css")}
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
    if not count:
        # Owner ABI methods have a generated r# prefix and their own error type.
        owner, = [k for k in owners if name.startswith(k+"_")]
        method = name.removeprefix(owner+"_")
        code = code.replace("LaserError::Fail(417)", "Error::Refused")
        owners[owner], count = re.subn(r"(?m)^    pub fn r#"+method+r"\(.*\{\n",
                                       lambda m:m[0]+code,owners[owner])
    assert count == 1, name
for key, unit in owners.items():
    path = directory/(key+".rs")
    path.write_text(unit)
    run("rustc","--crate-type=rlib","--crate-name",key,"--edition=2021","-O","-L","native=.",
        "-l","static="+key,path,"-o",directory/("lib"+key+".rlib"))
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
# The paragraph consumes the descriptor directly. The returned public
# item is a separate projection. Corrupt each successful path alone.
store = (scratch/"store/store.rs").read_text()
for method, width, mode in [("descriptor", 10, 5), ("items", 7, 7)]:
    start = store.index("pub fn r#" + method + "(")
    insert = store.index(")?;",store.index("status(",start))+3
    store = store[:insert]+"""
        if pair as u32 == 1 && std::env::var("TE_FAULT").ok().as_deref() == Some("answerMODE") {
            for row in arg_dst.chunks_exact_mut(WIDTH) {
                if row[0] == 3 {
                    eprintln!("TE_WRONG MODE");
                    row[1] ^= 1;
                }
            }
        }
""".replace("MODE",str(mode)).replace("WIDTH",str(width))+store[insert:]
(directory/"store.rs").write_text(store)
paragraph = (scratch/"paragraph/paragraph.rs").read_text()
assert "../store/store.rs" in paragraph
(directory/"paragraph.rs").write_text(paragraph.replace("../store/store.rs","store.rs"))
run("rustc","--crate-type=rlib","--crate-name","paragraph_k","--edition=2021","-O","-L","native=.",
    "-l","static=paragraph","faults/paragraph.rs","-o","faults/libparagraph_k.rlib")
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
lib = dest/"text/engine/src/lib.rs"
lib.write_bytes(lib.read_bytes() + (oracle/"call_probe.rs").read_bytes()
                + (here/"itemize/oracle/public.rs").read_bytes())
linebreak = lib.with_name("linebreak.rs")
linebreak.write_bytes(linebreak.read_bytes() + (oracle / "token_probe.rs").read_bytes())
flags = flags_for(False)
for k,v in flags.items():
    for libname in ("engine_k", "paragraph_k"):
        file = "lib"+libname+".rlib"
        v = v.replace(str(scratch/file),str(directory/file))
    flags[k] = v + f" -L dependency={directory}"
# The bidi hook adds a direct crate search path using env!("TMPDIR").
# Point it at the instrumented copies for this negative workspace only.
(dest/"text/engine/build.rs").write_text(
    'fn main(){println!("cargo:rustc-link-search=crate={}/faults",env!("TMPDIR"));}\n')
env = dict(os.environ, **flags, CARGO_TARGET_DIR=str(directory/"target"), RUST_TEST_THREADS="1")
log = run("cargo", "test", "--locked", "--offline", "--no-run", "--message-format=json",
          "-p", "exact-text", "-p", "exact-text-balance", "-p", "exact-text-typeset", cwd=dest,env=env)
commands[-1] = commands[-1].replace("&& RUSTFLAGS=", "&& CARGO_TARGET_DIR=$TMPDIR/faults/target RUSTFLAGS=")
# Check each pinned local Unicode test separately. A passing suite or a
# call from another test cannot witness dispatch for an individual case.
def refuse(exe, package, test, name):
    args = ["--exact", test] if test else []
    attempt = run(exe, *args, cwd=package, env=dict(env, TE_FAULT=name), probe=True)
    commands[-1] = commands[-1].replace("&& ", f"&& RUST_TEST_THREADS=1 TE_FAULT={name} ")
    if not (attempt.returncode and "TE_SKIPPED "+name in attempt.stdout and
            "test result: FAILED" in attempt.stdout):
        print(name, attempt.returncode, attempt.stdout[-1300:], flush=True)
        raise RuntimeError(f"undetected early return at {name} in {test or exe.name}")


def unicode_samples(exe, package, log):
    scan = ["te_window_open", "te_window_step"]
    paragraph = ["te_direction_start", "te_direction_read"]
    visual = paragraph + ["te_direction_copy_line"]
    checks = {
        "grapheme_break": scan,
        "line_break": scan,
        "bidi_classes": visual,
        "bidi_characters": visual,
        "harness_rejects_seeded_rule_failures": visual,
        "bracket_stack_overflow_discards_preceding_pairs": paragraph,
    }
    passed = sorted(re.findall(r"^test (\S+) \.\.\. ok$", log, re.M))
    assert passed == sorted(checks), passed
    for case, entries in checks.items():
        for name in entries:
            assert name in required
            refuse(exe, package, case, name)
    source = package/"tests/unicode_conformance.rs"
    return dict(sha256=hashlib.sha256(source.read_bytes()).hexdigest(), passed=passed,
                refused=checks, attempts=sum(map(len, checks.values())))


unicode = None
witnesses = {}
wrong = {}
corrupt = {
    1: "grapheme::tests::ascii_controls_across_chunks",
    2: "line_break",
    3: "checkpoints_resume_weak_types_and_lookahead",
    6: "te_witness_native",
    7: "te_witness_native",
    5: "an_undecorated_empty_box_does_not_split_a_shaping_run",
    4: "linebreak::te_witness_native_tokens",
}
for line in sorted(log.splitlines()):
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
    if row["target"]["name"] == "unicode_conformance":
        assert unicode is None
        unicode = unicode_samples(exe, package, log)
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
# These two functions run in Drop, which intentionally discards the
# result. Check the actual adapter call and safe unwinding in its original
# test, then require the skipped call to fail an independent state test.
drops = {"te_itemize_cancel", "te_itemize_cancel_shape"}
assert drops <= witnesses.keys()
probe = directory/"cancel_probe"
run("rustc", "--edition=2021", "--test", oracle/"cancel_probe.rs",
    "--extern", "engine_k=faults/libengine_k.rlib", "-L", "native=.", "-o", probe)
control = run(probe, cwd=directory, env=env)
drop_tests = {}
refused = {}
for name,(exe,package,test) in sorted(witnesses.items()):
    if name in drops:
        assert test and "test "+name+" ... ok" in control
        output = run(exe, "--exact", test, "--nocapture", cwd=package, env=dict(env, TE_FAULT=name))
        commands[-1] = commands[-1].replace("&& ", f"&& RUST_TEST_THREADS=1 TE_FAULT={name} ")
        assert "TE_SKIPPED "+name in output and "1 passed; 0 failed" in output
        drop_tests[name] = [package.name, test]
        exe,package,test = probe,directory,name
    refuse(exe, package, test, name)
    refused[name] = [package.name, test or exe.name.split("-")[0]]
assert unicode is not None
print("Unicode samples",len(unicode["passed"]),"dispatch checks",unicode["attempts"],flush=True)
assert pin == compiler_pin()
result.write_text(json.dumps(dict(ok=True,compiler_pin=pin,rust_pin=rust_pin,rustc=rustc,
                                  commands=commands,refused=refused,wrong_answers=wrong,drop_tests=drop_tests,
                                  unicode_samples=unicode),indent=2)+"\n")
print("early returns refused",len(refused),flush=True)
