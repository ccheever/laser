"""Compare the same package, dependent and CLI suites on both builds."""
from pathlib import Path
import os
import re
import shlex
import shutil
import subprocess

from adapter.install import fixtures, prepare
from results import summarize

cases = ["hosts_cli", "interfaces_cli", "build_why_standalone", "build_why"]


def comparable(row):
    return (not row["build_error"] and row["passed"] + row["failed"] > 0
            and row["failed"] == len(row["failures"])
            and row["exit"] == (101 if row["failed"] else 0))


def matches(stock, linked):
    return (comparable(stock) and comparable(linked)
            and all(stock[key] == linked[key] for key in ("passed", "failed", "ignored"))
            and sorted(stock["failures"]) == sorted(linked["failures"]))


def integrate(run, tree, dest, section):
    section["fixture"] = ("Temporary roots in support, leases and state_tests relocated to scratch. "
                          "Four assigned test sources match the pin.")
    temp = Path(os.environ.get("TMPDIR", dest.parent.parent/"tmp")).resolve()
    temp.mkdir(exist_ok=True, parents=True)
    os.environ["TMPDIR"] = str(temp)
    os.environ.pop("RUST_TEST_THREADS", None)
    rustdoc = os.environ.get("RUSTDOCFLAGS", "")
    exe = dest.parent/"debug/exact"
    nested = dest/"nested"
    nested.mkdir(exist_ok=True)
    shutil.copy("oracle/adapter/cargo.py", nested/"cargo")
    run("cargo", "build", "--offline", "--locked", "-p", "exact-web-bake", cwd=tree)
    stock = section["stock"] = {}

    def suite(label, package, args=(), flags=()):
        cmd = ["cargo", "test", *opts, "--no-fail-fast", "-p", package, *args, "--", "--test-threads=1", *flags]
        print(prefix+shlex.join(cmd), flush=True)
        env = os.environ.copy()
        if label == "build_why_standalone_hourly":
            env.update(EXACT_WEB_BAKE=str(exe.with_name("exact-web-bake")),
                       INSPECT_CARGO=shutil.which("cargo"), PATH=str(nested)+os.pathsep+env["PATH"])
        p = subprocess.run(cmd, capture_output=True, cwd=tree, text=True, env=env)
        log = p.stdout+"\n"+p.stderr
        (dest/(prefix+label+".log")).write_text(log)
        fatal = re.search(r"^error(?:\[E\d+\]|: (?:couldn.t read|doctest|could not compile|linking|failed to))", log, re.M)
        row = dict(command=shlex.join(cmd), exit=p.returncode, build_error=bool(fatal))
        summarize(log, row, bool(flags), dest, tree, temp)
        print(prefix+label, p.returncode, row["passed"], row["failed"], row["ignored"], flush=True)
        outputs[label] = row

    for control in (True, False):
        prefix = "stock_" if control else ""
        outputs = stock if control else section
        overlay = dest/(prefix+"overlay")
        opts = ["--offline", "--locked", "--config",
                "profile.dev.package.exact-session.codegen-units="+("196" if control else "197")]
        if control:
            fixtures(tree, overlay)
            os.environ.update(RUSTC_WRAPPER=str(Path("oracle/adapter/rustc.py").resolve()),
                              INSPECT_OVERLAY=str(overlay), EXACT_SESSION_TEST_PREBUILT="1",
                              SES_INSPECT_CONTROL="1")
        else:
            del os.environ["SES_INSPECT_CONTROL"]
            from runtime import perturbed
            section["perturbed"]=perturbed(run,tree,dest,exe,temp)
            prepare(tree, overlay, dest, run)
            run("cargo", "build", *opts, "-p", "exact-cli", "--bins", cwd=tree)
        os.environ["RUSTDOCFLAGS"] = (rustdoc+" -Ldependency="+str(overlay)).strip()
        symbols = subprocess.check_output(["nm", exe], text=True)
        for entry in ("ses_select", "ses_lookup", "ses_inspect_link_plan",
                      "ses_inspect_property", "ses_style_read", "ses_inspect_studio"):
            assert ("laser_"+entry in symbols) != control, entry
        if control:
            from live import exercise
            section["stock_live"]=exercise(exe,tree,temp)
        if not control:
            from controls import controls
            section["controls"] = {}
            controls(tree, dest, section["controls"])
            from live import exercise
            section["live"] = exercise(exe, tree, temp)
            assert section["live"]==section["stock_live"]
            print("Shared badge CLI", len(section["live"]), flush=True)
        for name in cases:
            suite(name, "exact-session", ["--test", name])
            if name=="interfaces_cli":
                assert "test shared_declaration_lookup_reports_both_use_ids ... ok" in (dest/(prefix+name+".log")).read_text()
            suite(name+"_hourly", "exact-session", ["--test", name], ["--ignored"])
        suite("same_length", "exact-session", ["--lib"],
              ["hostless_inspection_refuses_a_same_length_edit_after_its_source_read"])
        suite("dependent", "exact-session-host-engine")
        suite("session", "exact-session")
        if control:
            import json
            Path("stock.json").write_text(json.dumps(stock["session"], indent=2)+"\n")
    for row in stock.values():
        if row["failures"]:
            changed = dict(row, failures=["different_name", *row["failures"][1:]])
            assert not matches(row, changed)
    diff = section["mismatches"] = [key for key in stock if not matches(stock[key], section[key])]
    section["all_requested_targets_passed"] = all(section[key]["exit"] == 0 for key in stock)
    section["full_crate"] = comparable(section["session"]) and section["session"]["exit"] == 0
    print("Suites compared", len(stock), "mismatches", diff, flush=True)
    return not diff

