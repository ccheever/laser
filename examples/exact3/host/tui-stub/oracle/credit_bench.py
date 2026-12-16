"""Time a single listener with two slots and overlapping reservations."""
import os
from pathlib import Path
import platform
import shutil
import subprocess

tmp = Path(os.environ["TMPDIR"]) / "credit-bench"
tmp.mkdir(exist_ok=True, parents=True)
for path in ("serve/credit.lsrk", "shared/budget_guard.lsrk", "shared/latest_binary_slot.lsrk"):
    shutil.copy(path, tmp)
source = Path(os.environ["RUST_TREE"], "host/tui-stub/src/serve_js/net_rt.rs").read_text()
stock = source[source.index("pub(super) struct BudgetGuard"):source.index("pub(super) enum WsOutbound")]
replace = Path("serve/oracle/adapter/credit.rs").read_text()
trace = Path("serve/oracle/credit_cases.rs").read_text()


def module(body):
    return ("{mod net_rt {use std::sync::{Arc,Mutex,atomic::{AtomicUsize,Ordering}};\n"
            + body + "}\n" + trace + "}\n")


(tmp / "bench.rs").write_text('#![allow(dead_code, unused_imports)]\nmod tui_abi { include!("credit.rs"); }\n'
                              + "mod stock " + module(stock) + "mod adapted " + module(replace)
                              + Path("serve/oracle/bench.rs").read_text())
subprocess.run([os.environ["LASER"], "build", "credit.lsrk", "--release", "--lean",
                "--emit-abi", ".", "--static-lib", "libcredit.a"], cwd=tmp, check=True)
subprocess.run(["rustc", "--edition=2024", "-Copt-level=3", "bench.rs", "-L", ".", "-lstatic=credit"],
               cwd=tmp, check=True)
exe = tmp / "bench"
subprocess.run([exe, "verify"], check=True)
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
Path("serve/bench.csv").write_text("\n".join(records) + "\n")
