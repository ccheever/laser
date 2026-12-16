"""Measure K and Rust dispatch with identical stock VM code in one test binary."""
from pathlib import Path
import os
import subprocess

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
abi = target/"ibx-check/replay-abi"
assert os.environ["K_PIN"][:12] in (abi/"ibx.rs").read_text().splitlines()[0]
work = target/"ibx-paused"
work.mkdir(exist_ok=True)
os.environ["TMPDIR"] = str(work)
import prepare

prepare.harvest()
prepare.link(abi)
client = Path("oracle/local_calls.rs").read_text()
setup = client[client.index("    let mut b ="):client.index("    let mut owner")]
exercise = client[client.index("    let mut owner"):client.index("    std::fs::write")]
exercise = exercise.replace("Owner::new(&vm)", "Owner::new(vm)").replace("for (index,", "for (_index,")
exercise = exercise[:exercise.index("    let mut cases")] + exercise[exercise.index("    for (_index,"):]
exercise = exercise[:exercise.index("        writeln!(log,")] + exercise[exercise.index("        let mut job = live.remove"):]
body = "use super::*; use std::io::Write; fn build_vm() -> IbexAppCarrier {\n"+setup+"vm\n}\n"
for name in ["stock","adapted","equivalent"]:
    adapter = Path("oracle/paused_stock.rs" if name=="stock" else "oracle/adapter/local_calls.rs").read_text()
    if name=="equivalent":
        adapter = adapter.replace("k::ibx_shared_", "super::matched::ibx_shared_")
    body += "mod "+name+" { use super::*;\n"+adapter
    body += "pub(super) fn play(vm:&IbexAppCarrier)->Vec<u8>{\n"+exercise+"log\n}\n"
    if name=="adapted":
        body += "pub(super) fn job_bytes()->usize { std::mem::size_of::<Paused>() }\n"
    body += "}\n"
body += Path("oracle/bench_paused.rs").read_text()
with (prepare.src/"carrier/local.rs").open("a") as f:
    print("\n#[cfg(test)] mod costs {",body,"}",file=f)
dest = work/"paired-paused.txt"
dest.unlink(missing_ok=True)
os.environ["IBX_PAIRS"] = str(dest)
subprocess.run(["cargo","test","--offline","--locked","-p","exact-js-ibex",
    "--config","profile.test.package.exact-js-ibex.opt-level=3","--all-features",
    "--lib","paired_worker_cost","--","--test-threads=1"],cwd=prepare.overlay,check=True)
print(dest.read_text(),end="")
