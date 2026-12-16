"""Time a single listener with two slots and overlapping reservations."""
import os
from pathlib import Path
from serve_bench import sample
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
sample(exe, "serve/bench.csv")
