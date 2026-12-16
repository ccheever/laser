"""Exercise the feature-gated shaper constructor on the host, without JNI."""
from pathlib import Path
import json
import os
import re
import sys

group = Path(__file__).resolve().parents[1]
os.chdir(group.parent)
sys.path.insert(0, str(group.parent/"oracle"))
sys.dont_write_bytecode = True
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"tier2"
work = target/"android_hybrid/groups/window"
(work/"abi").mkdir(parents=True, exist_ok=True)
os.environ.update(TMPDIR=str(work), CARGO_TARGET_DIR=str(target), CARGO_PROFILE_TEST_DEBUG="0")
if "RUST_TREE" not in os.environ:
    os.environ["RUST_TREE"] = str(Path(os.environ["LANE_ROOT"])/"rust")
import check
import bridge
import combined
import integration

# The Android harness always links the group archive. The unmodified
# reference has no calls to it. The joined adapter replaces it below.
combined.joined(work, ["window"])
check.run([check.LASER,"build","hybrid.lsrk","--release","--lean",
           "--static-lib","libfields.a","--emit-abi","abi"])
flags = check.FLAGS+" --cfg exact_tier2_text"
cmd = ["cargo", "test", "--offline", "--locked", "-p", "exact-android",
       "--features", check.FEATURES[1]+",tier2-text", "--test", "tier2_text"]
env = dict(os.environ, RUSTFLAGS=flags, AH_ABI=str(work/"abi"),
           AH_ADAPTER=str(work), RUST_TEST_THREADS="1")
case = "tier2_grid_calc_env_mount_unmount_and_multi_window_create_in_app"
results = dict(flags=flags, command=cmd, compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"])
for name in ("reference", "adapter"):
    tree = check.workspace()
    if name=="adapter":
        bridge.install(check.ROOT, tree/"android/hybrid", ["window"], work, faults=True)
    log = work/(name+".log")
    results[name] = integration.suite(tree,cmd,env,log)
    assert case+" ... ok" in log.read_text()
binary, = re.findall(r"Running tests/tier2_text.rs \((.+)\)", log.read_text())
results["bypass"] = "ah_window_resume"
results["negative"] = integration.suite(tree,[binary,case],dict(env,AH_SKIP=results["bypass"]),
                                        work/"bypass.log",True)
(group/"oracle/tier2.json").write_text(json.dumps(results,indent=2)+"\n")
