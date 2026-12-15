"""Exercise observer failures separately from the unchanged Rust suites."""
import os
from pathlib import Path
import shutil


def check(work, root, run, info):
    # Never append a synthetic test to the overlay used for the real suites.
    copies = work/"lookup-probe"
    if copies.exists():
        shutil.rmtree(copies)
    shutil.copytree(root, copies)
    module = copies/"store/file-host/src/native/names.rs"
    with module.open("a") as f:
        f.write("\n"+Path("core/oracle/metadata.rs").read_text())
        f.write("\n"+Path("core/oracle/control.rs").read_text())
    actions = work/"control-answers.txt"
    actions.unlink(missing_ok=True)
    os.environ["FH_CONTROL_TRACE"] = str(actions)
    trace = work/"lookup-answers.txt"
    trace.unlink(missing_ok=True)
    os.environ["FH_METADATA_TRACE"] = str(trace)
    case = "native::names::fh_core_metadata"
    result = run("rung3", "cargo", "test", "--offline", "--locked", "--release",
                 "--target-dir", work/"lookup-target", "-p", "exact-store-file-host",
                 "--lib", "native::names::fh_core_", cwd=copies)
    control = "native::names::fh_core_control"
    assert "2 passed; 0 failed; 0 ignored" in result
    assert all(f"test {name} ... ok" in result for name in (case, control))
    expected = Path("core/oracle/vectors.txt").read_text().splitlines()
    got = actions.read_text().splitlines()
    assert len(got) == 74 and got == [r for r in expected if r.startswith("control ")]
    info["control_probe"] = dict(test=control, observations=len(got))
    rows = trace.read_text().splitlines()
    assert len(rows) == 45 and rows == Path("core/oracle/lookup.txt").read_text().splitlines()
    info["lookup_probe"] = dict(test=case, observations=len(rows))
