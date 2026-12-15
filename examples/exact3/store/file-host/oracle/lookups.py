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
    trace = work/"lookup-answers.txt"
    trace.unlink(missing_ok=True)
    os.environ["FH_METADATA_TRACE"] = str(trace)
    case = "native::names::fh_core_metadata"
    result = run("rung3", "cargo", "test", "--offline", "--locked", "--release",
                 "--target-dir", work/"lookup-target", "-p", "exact-store-file-host",
                 "--lib", case, "--", "--exact", cwd=copies)
    assert "1 passed; 0 failed; 0 ignored" in result and f"test {case} ... ok" in result
    rows = trace.read_text().splitlines()
    assert len(rows) == 45 and rows == Path("core/oracle/lookup.txt").read_text().splitlines()
    info["lookup_probe"] = dict(test=case, observations=len(rows))
