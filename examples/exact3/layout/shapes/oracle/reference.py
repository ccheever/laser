"""Build unchanged crate copies with just their locked dependency closure."""
import os
import shutil
import subprocess
from pathlib import Path

lane = Path(os.environ["LANE_ROOT"])
src = lane / "rust"
dst = lane / "scratch/reference"
dst.mkdir(exist_ok=True)
for name in ("shapes", "unit"):
    target = dst / "layout" / name
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(src / "layout" / name, target)
manifest = (src / "Cargo.toml").read_text()
package = manifest[manifest.index("[workspace.package]"):manifest.index("# ibex3")]
profile = manifest[manifest.index("[profile.release]"):manifest.index("# The wasm")]
(dst / "Cargo.toml").write_text(
    '[workspace]\nmembers = ["layout/shapes", "layout/unit"]\nresolver = "2"\n'
    + package + profile
)
parts = (src / "Cargo.lock").read_text().split("[[package]]")
keep = [p for p in parts[1:] if p.split('"')[1] in ("exact-layout-shapes", "exact-layout-unit", "libm")]
assert len(keep) == 3
(dst / "Cargo.lock").write_text("[[package]]".join([parts[0]] + keep))
for command in ["test", "build"]:
    subprocess.run(["cargo", command, "--offline", "--locked", "--release",
                    "-p", "exact-layout-shapes", "-p", "exact-layout-unit"] if command == "build"
                   else ["cargo", command, "--offline", "--locked", "--release",
                         "-p", "exact-layout-shapes"], cwd=dst, check=True)

# Replay every call from the original assertions with both implementations.
import re
tests = (src / "layout/shapes/tests/exclusions.rs").read_text()
names = re.findall(r"#\[test\]\nfn (\w+)\(", tests)
assert len(names) == 7
(dst.parent / "fixtures.rs").write_text(
    tests.replace("#[test]", "") + "\npub fn run() {\n"
    + "".join(f"    {name}();\n" for name in names) + "}\n"
)
