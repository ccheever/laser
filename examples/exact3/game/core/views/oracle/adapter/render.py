"""Re-run each render body in isolation with recording enabled.

The unmodified Cargo suite runs separately. Reuse its exact artifacts,
including the registered game and the instrumented generated binding.
"""
import json
from pathlib import Path
import re
import subprocess

tests = Path("integrated/game/core/tests")
source = (tests/"render.rs").read_text()
cases = re.findall(r"^#\[test\]\nfn (\w+)\(\)", source, re.M)
assert cases and len(set(cases)) == source.count("#[test]")
entries = Path("entry-names").read_text().splitlines()
driver = Path("render_witness.rs")
driver.write_text(source.replace("#[test]\n", "") + """
#[path="integrated/game/core/tests/games/mod.rs"]
mod games;
fn main() {
    exact_game_core::kv::start(0);
    match std::env::args().nth(1).unwrap().as_str() {
""" + "".join(f'        "{name}" => {name}(),\n' for name in cases) + """
        _ => unreachable!(),
    }
    println!("observed {}", exact_game_core::kv::observed_calls());
}
""")
# Warnings also have a target, but only artifact records name outputs.
messages = map(json.loads, Path("suite.jsonl").read_text().splitlines())
artifacts = [m for m in messages if m["reason"] == "compiler-artifact"]
deps = sorted({str(Path(f).parent) for a in artifacts for f in a.get("filenames", [])})
args = ["rustc", "--edition=2021", str(driver), "-Lnative=.", "-o", "render_witness"]
args.extend("-Ldependency=" + path for path in deps)
for name in ("exact_game_core", "exact_game_drift"):
    lib, = {f for a in artifacts if a.get("target", {}).get("name") == name
            for f in a["filenames"] if f.endswith(".rlib")}
    args.extend(["--extern", f"{name}={lib}"])
subprocess.run(args, check=True)
for case in cases:
    output = subprocess.check_output(["./render_witness", case], text=True, timeout=180)
    mask = int(output.splitlines()[-1].removeprefix("observed "))
    calls = [name for i, name in enumerate(entries) if mask & (1 << i)]
    assert calls, case
    print(case, *calls, flush=True)
