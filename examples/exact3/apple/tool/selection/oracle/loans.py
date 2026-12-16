from pathlib import Path
import re
import subprocess


def check(folder):
    source = Path("oracle/adapter/views.rs").read_text()
    (folder/"capacity.in").write_text(source[source.index("pub fn larger("):])
    (folder/"loans.rs").write_bytes(Path("oracle/loans.rs").read_bytes())
    cmd = ["rustc", "--edition=2021", "-O", "--test", "loans.rs", "-L", "native=.", "-l", "static=selection", "-o", "loans"]
    subprocess.run(cmd, cwd=folder, check=True)
    output = subprocess.check_output(["./loans"], cwd=folder, text=True)
    print(output, flush=True)
    count = int(re.search(r"test result: ok\. (\d+) passed", output)[1])
    if count != 3 or "worker_stderr_sizes_and_retries ... ok" not in output:
        raise RuntimeError("no buffer tests ran")
    return dict(command=" ".join(cmd) + " && ./loans", passed=count, stderr_inputs=1_000_000)
