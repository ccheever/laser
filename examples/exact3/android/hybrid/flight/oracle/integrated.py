"""Run the full package with delta and flight in the same release graph."""
import json
import re
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path.cwd() / "oracle"))
import check as c
import bridge
import combined
import integration

work = c.WORK
tree = c.workspace()
features = c.FEATURES
cmd = ["cargo", "test", "--offline", "--locked", "-p", "exact-android", *features, "--no-fail-fast"]
env = dict(os.environ, RUSTFLAGS=c.FLAGS, RUST_TEST_THREADS="2", CARGO_NET_OFFLINE="true")
users = c.run(["cargo", "tree", "--offline", "--locked", "--workspace", "-i", "exact-android",
               "--depth", "1"], tree, env=env)
print(users, flush=True)
c.LOG.append(" ".join(cmd))
stock = integration.suite(tree, cmd, env, work / "stock.log")
groups = [name for name in combined.groups() if name in ("media", "dialogs", "delta", "flight")]
assert groups == ["media", "dialogs", "delta", "flight"]
inputs = combined.joined(work, groups)
(work / "abi").mkdir(exist_ok=True)
print(c.run([c.LASER, "build", "hybrid.lsrk", "--release", "--lean",
             "--static-lib", "libfields.a", "--emit-abi", "abi"]), flush=True)
pkg = tree / "android/hybrid"
entries = bridge.install(c.ROOT, pkg, groups, work)
assert {"ah_flight_drive", "ah_buffer_view", "ah_delta_encode_delta",
        "ah_invoker_view", "ah_live_reset"} <= entries.keys()
for test in (pkg / "tests").rglob("*.rs"):
    assert test.read_bytes() == (Path(os.environ["RUST_TREE"]) / test.relative_to(tree)).read_bytes()
c.LOG.append(" ".join(cmd))
linked = integration.suite(tree, cmd, dict(env, AH_ABI=str(work / "abi"), AH_ADAPTER=str(work)),
                           work / "linked.log")
assert linked == stock

def outcomes(path):
    return sorted(re.findall(r"^test (\S+) \.\.\. (\w+)", path.read_text(), re.M))

cases = outcomes(work / "stock.log")
assert len(cases) == sum(stock.values()) and cases == outcomes(work / "linked.log")
data = dict(matched_tests=len(cases), groups=groups, inputs=inputs, stock=stock, linked=linked,
            commands=c.LOG, dependents=users.strip().splitlines()[1:], rustflags=c.FLAGS)
(work / "integrated.json").write_text(json.dumps(data, indent=2)+"\n")
