from pathlib import Path
import os
import re
import subprocess


def check(folder):
    original = Path(os.environ["RUST_TREE"]) / "apple/tool/src/selection.rs"
    for name, file in [("reference", original), ("linked", Path("oracle/adapter/queries.rs"))]:
        source = file.read_text()
        start = source.index("pub fn image_roots(")
        end = source.index("\n}", start) + 2
        (folder / (name + ".in")).write_text(source[start:end] + "\n")
    source = Path("oracle/adapter/views.rs").read_text()
    (folder/"capacity.in").write_text(source[source.index("pub fn larger("):])
    (folder/"loans.rs").write_bytes(Path("oracle/loans.rs").read_bytes())
    cmd = ["rustc", "--edition=2021", "-O", "--test", "loans.rs", "-L", "native=.", "-l", "static=selection", "-o", "loans"]
    subprocess.run(cmd, cwd=folder, check=True)
    output = subprocess.check_output(["./loans","--show-output"], cwd=folder, text=True)
    print(output, flush=True)
    count = int(re.search(r"test result: ok\. (\d+) passed", output)[1])
    if count != 4 or "worker_stderr_sizes_and_retries ... ok" not in output:
        raise RuntimeError("no buffer tests ran")
    inputs = int(re.search(r"stderr_inputs=(\d+)", output)[1])
    if inputs < 1_000_000:
        raise RuntimeError("incomplete stderr comparison")
    splits = int(re.search(r"split_symbol_cases=(\d+)", output)[1])
    if splits != 3:
        raise RuntimeError("incomplete split symbol comparison")
    return dict(split_symbol_cases=splits, command=" ".join(cmd) + " && ./loans --show-output", passed=count, stderr_inputs=inputs)
