"""Run the default non-native API and both Rust sequence arithmetic modes."""
from pathlib import Path
import json
import os
import sys
import runpy

sys.path.insert(0, str(Path.cwd() / "oracle"))
import bridge
import check as c
import integration

tree = c.workspace()
pkg = tree / "android/hybrid"
base = ["cargo", "test", "--offline", "--locked", "-p", "exact-android"]
work = c.WORK
env = dict(os.environ, RUSTFLAGS="", CARGO_NET_OFFLINE="true", RUST_TEST_THREADS="1")
results = {}
for mode in ("reference", "adapter"):
    if mode == "adapter":
        bridge.install(c.ROOT, pkg, ["flight"], work)
        env.update(AH_ABI=str(work / "abi"), AH_ADAPTER=str(work))
    runpy.run_path(str(c.ROOT / "flight/oracle/setup.py"))["extra"](pkg, c.ROOT / "flight/oracle")
    results[mode] = {}
    for flag in ("true", "false"):
        settings = ["--config", "profile.test.package.exact-android.overflow-checks=" + flag,
                    "--config", "profile.test.package.exact-android.debug-assertions=" +
                    ("false" if flag == "true" else "true")]
        cmd = base + settings + ["--lib", "ah_flight_sequence_limit"]
        c.LOG.append(" ".join(cmd))
        results[mode][flag] = integration.suite(tree, cmd, env, work / f"{mode}-{flag}.log")
    cmd = base + ["--test", "flight_1247"]
    c.LOG.append(" ".join(cmd))
    results[mode]["flight"] = integration.suite(tree, cmd, env, work / f"{mode}-flight.log")
assert results["reference"] == results["adapter"]
results["commands"] = c.LOG
(work / "products.json").write_text(json.dumps(results, indent=2)+"\n")
