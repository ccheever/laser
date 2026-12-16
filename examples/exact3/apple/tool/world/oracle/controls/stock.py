"""Run the failing outer tests on an unmodified, disposable reference tree."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

work = Path(os.environ["TMPDIR"]).resolve()
root = Path(os.environ["RUST_TREE"]).resolve()
stock = (work / "stock").resolve()
if not stock.exists():
    shutil.copytree(root, stock, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    subprocess.run(["git", "init", "-q"], cwd=stock, check=True)
for src in ["world.rs", "world_target.rs", "world_audit.rs", "world_tests.rs", "world_audit_tests.rs"]:
    rel = Path("apple/tool/src/build") / src
    assert (root / rel).read_bytes() == (stock / rel).read_bytes()

env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_PROFILE_DEV_DEBUG="0")
for key in ("CARGO_PROFILE_RELEASE_LTO", "CARGO_PROFILE_RELEASE_PANIC", "CARGO_MANIFEST_DIR"):
    env.pop(key, None)
cases = {
    "lib": "ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result",
    "compile_products": "caltrain_release_names_the_missing_app_source_carrier",
    "list": "row_recycle::row_recycle_seed_wrapper_anchors_match_current_swift_sources",
    "origin_startup": "all_origin_seed_anchors_resolve_exactly_once",
    "row_raster_host_sim": "row_raster_host_eligibility_swap_a11y_and_stale_restore_hold_on_simulator",
    "row_raster_link": "row_raster_compiles_with_session_view_and_emits_zero_symbols_when_unselected",
    "vectors": "arguments::argument_fixture_has_an_executed_scene_reference",
}
args = ["cargo", "test", "--offline", "--locked", "-p", "exact-apple-tool", "--no-fail-fast"]
for suite in cases:
    args += ["--lib"] if suite == "lib" else ["--test", suite]
args += ["--", "--exact", "--test-threads=1", *cases.values()]
log = work / "stock.log"
with log.open("w") as f:
    p = subprocess.run(args, cwd=stock, env=env, stdout=f, stderr=subprocess.STDOUT)
text = log.read_text(errors="replace")
observed = sorted(set(re.findall(r"^---- (\S+) stdout ----", text, re.M)))
results = dict(exact3_pin=env["EXACT3_PIN"], command=" ".join(args), status=p.returncode,
               failed=len(observed), failures=observed, excerpts={})
for case in observed:
    start = text.index("---- " + case + " stdout ----")
    part = text[start:].split("\nfailures:\n")[0]
    results["excerpts"][case] = part.replace(str(stock), "$TREE").replace(str(work), "$WORK").replace(str(work.parent), "$TARGET")[:1200]
b = subprocess.run(["bun", "game/web/bun-pin.mjs"], cwd=stock, env=env, text=True, capture_output=True)
results["bun"] = dict(command="bun game/web/bun-pin.mjs", status=b.returncode,
                      output=[s for s in b.stderr.splitlines() if s.startswith("error: ")])
if sys.platform == "darwin" and b.returncode and results["bun"]["output"]:
    plant = ["cargo", "test", "--offline", "--locked", "-p", "exact-apple-tool",
             "--test", "plant_life_world", "--", "--test-threads=1", "--ignored"]
    record = subprocess.run(plant, cwd=stock, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)
    (work / "stock-plant-refusal.log").write_text(record.stdout)
    names = re.findall(r"^---- (\S+) stdout ----", record.stdout, re.M)
    reasons = [line for line in record.stdout.splitlines() if line.startswith("error: Bun ")]
    assertion = [line for line in record.stdout.splitlines() if line.startswith("build apps/plant-life for iOS Simulator:")]
    if (record.returncode != 101 or len(names) != 1 or reasons != results["bun"]["output"]
            or len(assertion) != 1 or "test result: FAILED. 0 passed; 1 failed;" not in record.stdout):
        sys.exit("stock simulator refusal differs from Bun preflight")
    results["plant"] = dict(command=" ".join(plant),status=record.returncode,
                            failures=names,reason=reasons[0],assertion=assertion[0])
print(json.dumps(results, indent=2))
if not all("test " + name + " ..." in text for name in cases.values()):
    sys.exit("incomplete stock controls, see " + str(log))
Path("oracle/controls/results.json").write_text(json.dumps(results, indent=2) + "\n")
sys.exit(p.returncode or b.returncode)
