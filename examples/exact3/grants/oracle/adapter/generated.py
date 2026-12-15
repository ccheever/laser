"""Run the same grammar driver linked once to the oracle and once to K."""
import json, os, shutil, subprocess
from pathlib import Path

work = Path(os.environ["GR_WORK"])
def build(directory, dst, flags):
    env = os.environ.copy()
    env.pop("CARGO_ENCODED_RUSTFLAGS",None)
    if flags:
        env["CARGO_ENCODED_RUSTFLAGS"] = "-Clink-arg=" + str(work/"grants.o")
    records = subprocess.check_output(
        ["cargo","build","--offline","--locked","--release","--example","grammar",
         "--message-format=json-render-diagnostics","--manifest-path",str(directory/"Cargo.toml")],
        env=env,text=True)
    [exe] = [r["executable"] for r in map(json.loads,records.splitlines())
             if r.get("executable") and r["target"]["name"]=="grammar"]
    shutil.copy(exe,work/dst)
    return work/dst

original = work / "oracle"
integrated = work / "integration/grants"
assert (original/'examples/grammar.rs').read_bytes()==(integrated/'examples/grammar.rs').read_bytes()==Path(__file__).with_name("grammar.inc").read_bytes()
rust = build(original,"grammar-rust",False)
k = build(integrated,"grammar-k",True)
subprocess.run([k,rust],check=True)
