"""Run the consumer that actually parses an animation range in its regression suite."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import sys

sys.path.insert(0, 'oracle')
import check as c
from overlay import apply

work = c.work = c.target / "timelines-run"
abi = work / "abi"
report = c.report
c.stage = stage = report["rung3"]


def prepare(key):
    dst = work / key
    if dst.exists():
        shutil.rmtree(dst)
    # Use Forma's projected lock for these exact upstream packages. Only
    # route's test dependencies would otherwise pull in the whole engine.
    members = ["forma", "contract/lower"]
    paths = members + ["contract/types", "contract/analyze", "contract/syntax",
        "kernel/schema", "kernel/style", "location", "route", "engine/stdlib",
        "plan", "num", "motion", "color", "host/svg-file", "svg-parse"]
    fixtures = ["kernel/tables", "contract/tests", "contract/corpus", "contract/cli/tests/fixtures/termination",
                "diag/fixtures/lower-termination-bound"]
    for part in paths + fixtures:
        shutil.copytree(c.rust / part, dst / part)
    (dst / "apps/notebook").mkdir(parents=True)
    shutil.copy2(c.rust / "apps/notebook/app.contract", dst / "apps/notebook")
    for part in paths:
        if part not in members:
            manifest = dst / part / "Cargo.toml"
            manifest.write_text(re.sub(r'(?ms)^\[[^\n]*dev-dependencies\].*?(?=^\[|\Z)', '', manifest.read_text()))
    text = (c.rust / "Cargo.toml").read_text()
    projected = '[workspace]\nresolver="2"\nmembers=' + json.dumps(members) + "\n"
    for section in ["workspace.package", "profile.release", "profile.release.build-override"]:
        heading = "[" + section + "]"
        projected += heading + text.split(heading)[1].split("\n\n")[0] + "\n"
    (dst / "Cargo.toml").write_text(projected)
    pinned = (c.rust / "Cargo.lock").read_text()
    lock = Path("../../forma/oracle/Cargo.lock").read_text()
    for package in lock.split("[[package]]")[1:]:
        assert package.split("dependencies =")[0].strip() in pinned, package
    (dst / "Cargo.lock").write_text(lock)
    if key == "lower-overlay":
        apply(dst)


def check():
    report["compiler_pin"] = c.run("git", "rev-parse", "--verify", os.environ["K_PIN"]+"^{commit}").strip()
    report["rustc"] = c.run("rustc", "--version").strip()
    report["library_sha256"] = hashlib.sha256((abi / "libstyle.a").read_bytes()).hexdigest()
    # The upstream test checks acceptance only. Default::default() for
    # this i64 return means success with empty output, indistinguishable
    # from a valid default range to that test. Inject a refusal as well.
    controls = work / "lower-controls"
    controls.mkdir(exist_ok=True)
    src = (abi / "style.rs").read_text()
    marker = '==Ok("ks_timeline_parse")\n    }) {return Ok(Default::default());}'
    assert src.count(marker) == 1
    refusal = marker.replace("Default::default()", "-1")
    (controls / "style.rs").write_text(src.replace(marker, refusal))
    c.run("rustc", "-O", "--edition=2021", "--crate-name", "laser_style", "--crate-type", "rlib",
          controls / "style.rs", "-Lnative="+str(abi), "-lstatic=style", "--out-dir", controls)
    flags = f"-Ldependency={controls} --extern=laser_style={controls}/liblaser_style.rlib"
    trace = work / "lower.trace"
    for key in ("lower-stock", "lower-overlay"):
        prepare(key)
        trace.write_text("")
        env = dict(CARGO_PROFILE_RELEASE_LTO="off")
        if key == "lower-overlay":
            env.update(RUSTFLAGS=flags, RUSTDOCFLAGS=flags, KS_TRACE_PATH=str(trace))
        text = c.cargo(key, "test", "-p", "contract-lower", "--no-fail-fast", "--", "--test-threads=2", env=env)
        rows = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; .*? (\d+) filtered out", text)
        assert rows and all(f == "0" for _, _, f in rows), text
        stage[key] = dict(passed=sum(int(n) for n, _, _ in rows), ignored=sum(int(i) for _, i, _ in rows))
        if stage[key]["ignored"]:
            extra = c.cargo(key, "test", "-p", "contract-lower", "--test", "operand_limits",
                            "--", "--ignored", "--test-threads=1", env=env)
            passed = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;", extra)
            assert len(passed) == 1 and int(passed[0]) == stage[key]["ignored"], extra
            stage[key]["passed_separately"] = int(passed[0])
        print(key, stage[key], flush=True)
    assert stage["lower-stock"] == stage["lower-overlay"]
    stage["bindings"] = sorted(set(trace.read_text().splitlines()))
    required = {"ks_timeline_link", "ks_timeline_is_linked", "ks_timeline_parse"}
    assert required.issubset(stage["bindings"])
    name = "transition_and_range_accept_disabled_and_step_timing"
    stage["refused"] = {}
    for fault in ("ks_timeline_link", "ks_timeline_parse"):
        trace.write_text("")
        log = c.run("cargo", "test", "--release", "--offline", "--locked", "--manifest-path",
                    work/key/"Cargo.toml", "--target-dir", c.target/key, "-p", "contract-lower",
                    "--test", "llp1245_regressions", name, "--", "--exact",
                    env=dict(env, KS_SKIP_K=fault), rejected=True)
        assert required.issubset(trace.read_text().splitlines())
        assert name+" ... FAILED" in log and "test result: FAILED." in log, log
        assert "lower-attr-value" in log and "animation-range" in log
        stage["refused"][fault] = name
        print("Skipped", fault, "refused by", name, flush=True)


if __name__ == "__main__":
    try:
        check()
    except Exception as exc:
        report["failures"].append(repr(exc))
        raise
    finally:
        Path("timelines/dependent.json").write_text(json.dumps(report, indent=2)+"\n")
