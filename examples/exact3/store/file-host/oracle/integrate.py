"""Substitute the core methods in a disposable workspace. Leave all test modules intact."""
import os
import core
import re
import subprocess
from pathlib import Path


def bindings(work, run, stage):
    rlib = work/"libfh_k.rlib"
    run(stage, "rustc", "--edition=2021", "-O", "--crate-name", "fh_k", "--crate-type=rlib",
        "host.rs", "-Lnative=.", "-lstatic=fh", "-o", rlib)
    return ["--extern", "fh_k="+str(rlib), "-Ldependency="+str(work)]


def prepare(work, workspace, run, info=None):
    root = work/"integration"
    crate = workspace(root)
    core.adapt(crate)
    extern = bindings(work, run, "rung3")
    run("rung3", "rustc", "--edition=2021", "-O", *extern,
        Path("oracle/adapter/constants.rs").resolve(), "-o", work/"constants")
    run("rung3", "rustc", "--edition=2021", "-O", *extern,
        Path("core/oracle/stages.rs").resolve(), "-o", work/"stages")
    out = run("rung3", work/"stages").strip()
    report = re.fullmatch(r"cases (\d+) different 0", out)
    assert report and int(report[1]) == sum(4**n for n in range(9)),out
    if info is not None:
        info["stage_paths"] = info["parent_paths"] = int(report[1])
    run("rung3", "rustc", "--edition=2021", "-O", *extern,
        Path("core/oracle/streams.rs").resolve(), "-o", work/"streams")
    out = run("rung3", work/"streams").strip()
    report = re.fullmatch(r"reads (\d+) identity (\d+) raw_errno (\d+) expected (\d+)", out)
    assert report and int(report[1])==int(report[4]) and int(report[2])==1,out
    if info is not None:
        info["file_reads"],info["identity_reads"],info["raw_filename_errno"] = map(int,report.groups()[:3])
    unit, *constants = run("rung3", work/"constants").splitlines()
    (crate/"src/pool.rs").write_text(unit+"\n")
    debt = crate/"src/debt.rs"
    reference = debt.read_text()
    request = reference[reference.index("pub(crate) struct Request"):reference.index("impl Request")]
    state = reference[reference.index("pub(crate) struct Service"):reference.index("impl Service")]
    assert "fn " not in request + state
    debt.write_text("\n".join(constants+[request, state, Path("oracle/adapter/debt.rs").read_text()]))
    os.environ["RUSTFLAGS"] = os.environ["RUSTDOCFLAGS"] = " ".join(extern)
    # A second copy of the same package can otherwise reuse a probe binary.
    os.environ["CARGO_TARGET_DIR"] = str(work/"integration-target")
    return root


def suite(work, root, dependent, run, info, hourly=False):
    package = "exact-store-sqlite" if dependent else "exact-store-file-host"
    key = "hourly_service" if hourly else package
    args = ["cargo", "test", "--offline", "--locked", "--release", "--no-fail-fast", "-p", package]
    if hourly:
        args += ["--lib", "service_tests::", "--", "--ignored"]
    text = run("rung3", *args, cwd=root)
    (work/(key+".log")).write_text(text)
    results = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', text)
    assert results and all(failed=="0" for _,failed,_ in results)
    if not dependent and not hourly:
        assert not re.search(r"^test .*fh_core_", text, re.M), "observer tests in the stock suite"
        assert text.count("test service_tests::") == 5
        for prefix,count in [
            ("fault::",4), ("native::names_tests::",2),
            ("native::opens_tests::stopped_tests::",5),
            ("native::explore_tests::errors_tests::",7),
            ("native::explore_tests::medium_tests::",1),
        ]:
            lines=[line for line in text.splitlines() if line.startswith("test "+prefix) and " ... " in line]
            assert len(lines)==count,lines
            assert sum(" ... ok" in line for line in lines)==count-int("errors_tests" in prefix),lines
        assert text.count("test held_tests::a_light_request_is_32_entries_and_65_536_request_bytes ... ok") == 1
    if dependent:
        assert "seeded_interrupted_open_discards_staging_file ... ok" in text
    if hourly:
        assert "a_commit_call_pays_only_for_itself_at_24_000_mixed_rows ... ok" in text
    info[key] = dict(passed=sum(int(p) for p,_,_ in results), ignored=sum(int(i) for _,_,i in results))
    print(key, info[key], flush=True)
    info["passed"] += info[key]["passed"]


def hourly_errors(work, root, run, info):
    test = "native::explore_tests::errors_tests::hourly_every_failed_operation_keeps_the_api_promises"
    log = run("rung3", "cargo", "test", "--offline", "--locked", "--release",
              "-p", "exact-store-file-host", "--lib", test, "--", "--exact",
              "--ignored", "--nocapture", cwd=root)
    (work/"hourly_errors.log").write_text(log)
    result = re.search(r"error explorer: (\d+) failed operations, (\d+) findings", log)
    assert result and "1 passed; 0 failed; 0 ignored" in log,log[-2000:]
    info["hourly_errors"] = dict(passed=1, ignored=0, failed_operations=int(result[1]), findings=int(result[2]))
    info["passed"] += 1
    print("hourly_errors",info["hourly_errors"],flush=True)
