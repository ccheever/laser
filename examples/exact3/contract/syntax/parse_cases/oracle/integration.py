"""Exercise all landed parser adapters in the same test binary."""
from pathlib import Path
import json
import os
import sys
from adapter import audit

here = Path(__file__).resolve().parent
work = Path.cwd()


def artifacts(log):
    bins = {}
    deps = set()
    lib = None
    for line in log.splitlines():
        item = json.loads(line)
        if item["reason"] != "compiler-artifact":
            continue
        target = item["target"]["name"]
        if item["executable"] and item["profile"]["test"]:
            bins[target] = item["executable"]
        for path in item["filenames"]:
            if path.endswith(".rlib"):
                deps.add(Path(path).parent)
                if target == "contract_syntax":
                    lib = path
    assert lib, bins
    return bins, ["-Ldependency="+str(d) for d in sorted(deps)]+["--extern","contract_syntax="+lib]


def run_suite(run):
    run(sys.executable, here/"adapter/install.py")
    audit.instrument()
    run("rustc", "--edition", "2024", "--crate-name", "syntax_ffi", "--crate-type", "rlib",
        "binding.rs", "-O", "-L", work, "-l", "static=joined", "-o", "libsyntax_ffi.rlib")
    flags = "\x1f".join(["-L","dependency="+str(work),"--extern","syntax_ffi="+str(work/"libsyntax_ffi.rlib"),
                         "--check-cfg=cfg(steps_trace)","--check-cfg=cfg(cs_view_audit)"])
    env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS=flags, CARGO_ENCODED_RUSTDOCFLAGS=flags,
               RUST_TEST_THREADS="1")
    cargo = ["cargo","test","--offline","--locked","--no-fail-fast","-p"]
    with open("cargo.log","w") as log:
        def test(pkg, *args, **settings):
            return run(*cargo,pkg,*args,cwd=work/"work",env=dict(env,**settings),stderr=log)
        builds = test("contract-syntax","--no-run","--message-format=json-render-diagnostics")
        Path("builds.jsonl").write_text(builds)
        executables,libs = artifacts(builds)
        syntax = test("contract-syntax",CS_CASES_TRACE=str(work/"syntax.trace"))
        Path("syntax.log").write_text(syntax)
        dependent = test("contract-validate",CS_CASES_TRACE=str(work/"dependent.trace"))
        Path("validate.log").write_text(dependent)
    report = dict(syntax=audit.passed(syntax), contract_validate=audit.passed(dependent))
    print("Integrated",report,flush=True)
    run("rustc","--edition","2024","-O",here/"observe.rs", *libs,
        "-Ldependency="+str(work),"-o","adapted")
    report.update(audit.audit(executables))
    return report
