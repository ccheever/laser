"""Exercise the unmodified test executables with the oracle expressions disabled."""
import re
import json
from pathlib import Path

def suite(g, manifest, label, env=None):
    log = g.run(["cargo", "test", "--offline", "--locked", "--release",
                 "--manifest-path", manifest, "-p", "exact-gpu-vulkan", "--",
                 "--test-threads=1"], label, env=env)
    tests = sorted(re.findall(r"^test (.+?) \.\.\. ok$", log, re.M))
    assert tests and len(tests) == sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
    return tests

def compare(g, stage, s, bindings, expected):
    stock = suite(g, g.rust / "gpu/Cargo.toml", "stock")
    manifest = stage(False)
    tests = manifest.parent / "vulkan/tests"
    for name in ["admission.rs", "support/processor_tests.rs"]:
        assert (tests / name).read_bytes() == (g.rust / "gpu/vulkan/tests" / name).read_bytes()
    module = tests / "support/processor.rs"
    source = module.read_text()
    assert "fn original_" not in source and "fn held_to(" not in source
    assert "fn millions(" not in source and "let known = sets.iter()" not in source
    # Preserve cfg and crate layout. The adapter sees the compiler's generated
    # bindings, without a copy of the original numeric implementations.
    g.run(["rustc","--edition=2024","-O","--crate-type=rlib","--crate-name","bridge",
           bindings,"-L",f"native={s}","-lstatic=observations","-o",s/"libadapter.rlib"],"adapter-binding")
    env = {"CARGO_ENCODED_RUSTFLAGS": "\x1f".join(["--extern", f"bridge={s}/libadapter.rlib", "--check-cfg=cfg(harvest)"])}
    actual = suite(g, manifest, "adapter", env)
    assert actual == stock
    cases = [t for t in actual if t.startswith("processor_tests::")]
    assert cases == sorted(expected)
    refused = consumption(g, manifest, s, bindings, cases)
    return dict(arithmetic=arithmetic(g, manifest, s), damaged_results_refused=refused, stock=len(stock), adapter=len(actual), processor=len(cases),
                tests=actual, dependent="No library edge to private test support. Linux gpu-census belongs to the root overlay.")

def consumption(g, manifest, s, bindings, cases):
    """Catch an adapter that calls K but discards its answer for a Rust fallback."""
    # The check must observe damage after a successful ABI call. Keep the
    # return shape intact so a bad transport alone cannot satisfy this probe.
    effects = {
        "summary": "q[0]=0;",
        "order": "if q[0]>0 { q[0]=0; out_ret=17; }",
        "block": "q[0]=0;",
        "record": "if out_ret==0 && q[0]>0 { q[0]=0; out_ret=2; }",
        "mean": "q[1]=0;",
        "spread": "q[0]=0;",
        "delta": "q[0]^=1;",
        "identity": "q[0]^=1;",
        "rank": "q[0]=0;",
        "exact": "q[0]=0;",
        "sampling": "q[0]=0;",
    }
    entries = []
    def inject(m):
        entry = m[2]
        entries.append(entry)
        return m[1] + f"""
    if std::env::var("GV_DAMAGE").as_deref()==Ok("{entry}") {{
        {effects[entry.removeprefix("gv_processor_")]}
        eprintln!("damaged {entry}");
    }}
    Ok(out_ret)"""
    text = re.sub(r'(?ms)^(pub fn (gv_processor_\w+)\(.*?LaserError::from_status\(st\)\?;)\s*Ok\(out_ret\)',
                  inject, bindings.read_text())
    assert sorted(entries) == sorted("gv_processor_"+key for key in effects)
    probe = s/"consumption.rs"
    probe.write_text(text)
    archive = s/"libconsumption.rlib"
    g.run(["rustc","--edition=2024","-O","--crate-type=rlib","--crate-name","bridge",
           probe,"-L",f"native={s}","-lstatic=observations","-o",archive],"control-binding")
    out = g.run(["cargo","rustc","--offline","--locked","--release","--manifest-path",manifest,
                 "-p","exact-gpu-vulkan","--test","admission","--message-format=json","--",
                 "--extern",f"bridge={archive}"],"control-build")
    binary, = [a["executable"] for a in map(json.loads, out.splitlines()) if a.get("executable")]
    args = [binary, "processor_tests::", "--test-threads=1"]
    clean = g.run(args, "control-clean")
    assert sorted(re.findall(r"^test (processor_tests::\w+) \.\.\. ok$", clean, re.M)) == cases
    refused = {}
    for entry in entries:
        log = g.run(args, "damage-"+entry, (101,), {"GV_DAMAGE":entry})
        failed = re.findall(r"^test (processor_tests::\w+) \.\.\. FAILED$", log, re.M)
        assert failed and "damaged "+entry in log
        refused[entry] = failed
    return refused

def arithmetic(g, manifest, s):
    tests = manifest.parent / "vulkan/tests"
    (tests/"support/original.rs").write_bytes((g.rust/"gpu/vulkan/tests/support/processor.rs").read_bytes())
    # Let the mode test call the private spread on an empty column. Public
    # callers guard that case. Keep both implementations intact.
    for name in ["original", "processor"]:
        with (tests/f"support/{name}.rs").open("a") as handle:
            handle.write("\npub fn empty_column() { let _ = spread(std::iter::empty()); }\n")
    (tests/"modes.rs").write_bytes(Path("oracle/modes.in").read_bytes())
    results = {}
    for overflow, debug in [("yes", "no"), ("no", "yes")]:
        flags = ["--cfg","processor_checked"] if overflow == "yes" else []
        args = ["cargo","rustc","--offline","--locked","--release","--manifest-path",manifest,
                "-p","exact-gpu-vulkan","--test","modes","--message-format=json","--",
                "--extern",f"bridge={s}/libadapter.rlib", "-C", f"overflow-checks={overflow}",
                "-C", f"debug-assertions={debug}", *flags]
        out = g.run(args,"arithmetic-build-"+overflow)
        binary, = [a["executable"] for a in map(json.loads,out.splitlines()) if a.get("executable")]
        log = g.run([binary,"--test-threads=1"],"arithmetic-"+overflow)
        tests_run = re.findall(r"^test (\w+) \.\.\. ok$",log,re.M)
        assert tests_run and "0 failed" in log
        results[overflow] = dict(debug_assertions=debug, tests=tests_run)
    return results
