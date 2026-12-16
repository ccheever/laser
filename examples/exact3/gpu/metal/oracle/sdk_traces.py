"""Compare selector arguments and their order with the pinned Metal code."""
import os
from pathlib import Path
import shutil


def observe(work, run):
    host = Path(os.environ["RUST_TREE"], "gpu/metal/src/ffi/timestamps.rs").read_text()
    start = host.index("pub(crate) fn sample_timestamps(")
    end = host.index("pub(crate) fn resolve_timestamps(")
    reference = work / "request_reference.rs"
    reference.write_text("use super::*;\n" + host[start:end])
    shutil.copyfile("oracle/requests.rs", work / "requests.rs")
    run(["rustc", "--edition=2024", work / "requests.rs", "-o", work / "requests"],
        "requests-build.log")
    observations = run([work / "requests"], "requests.log")
    assert observations == Path("oracle/requests.tsv").read_text()
    return len(observations.splitlines())
