"""Rotate stock, stock control and K over the same in-memory trace."""
import os
from pathlib import Path
import platform
import subprocess


def sample(exe, output):
    records = ["sample,arm,elapsed_ns,max_rss_bytes,checksum"]
    checksum = None
    for i in range(9):
        arms = ["rust", "control", "k"]
        for arm in arms[i % 3:] + arms[:i % 3]:
            child = subprocess.Popen([exe, arm], stdout=subprocess.PIPE, text=True)
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            assert not child.returncode
            ns, value = map(int, child.stdout.read().split())
            if checksum is None:
                checksum = value
            assert value == checksum
            rss = usage.ru_maxrss * (1024 if platform.system() == "Linux" else 1)
            records.append(f"{i},{arm},{ns},{rss},{value}")
            print(records[-1], flush=True)
    Path(output).write_text("\n".join(records) + "\n")


def outbound():
    from runpy import run_path
    from build import stage
    from integrate import replace_between
    from sandbox import crate, prepare, work

    # Compile a fresh ABI without the call audit in the timed path.
    tmp = Path(os.environ["TMPDIR"]) / "outbound-bench"
    tmp.mkdir(exist_ok=True, parents=True)
    source = stage(tmp)
    subprocess.run([os.environ["LASER"], "build", source, "--release", "--lean",
                    "--emit-abi", tmp, "--static-lib", tmp / "libjoined.a"], check=True)
    prepare()
    src = crate / "src"
    install = run_path("serve/oracle/adapter/install.py")
    install["lifecycle"](src, (src / "serve_js.rs").read_text(), replace_between)
    subprocess.run(["cargo", "rustc", "--offline", "--locked", "-p", "exact-tui-stub",
                    "--features", "net", "--example", "retirement", "--", "-Copt-level=3",
                    "-L", str(tmp)], check=True, cwd=work, env=dict(os.environ, TUI_ABI=str(tmp / "joined.rs")))
    exe = Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples/retirement"
    subprocess.run([exe], check=True)
    sample(exe, "serve/outbound-bench.csv")


if __name__ == "__main__":
    outbound()
