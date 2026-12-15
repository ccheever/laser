"""Build the untouched package and an isolated copy with libm float calls."""
import json
import os
import re
import shutil
import subprocess
from pathlib import Path

src = Path(os.environ["RUST_TREE"])
dst = Path(os.environ["TMPDIR"]) / "reference"
dst.mkdir(exist_ok=True)
for name in ("shapes", "unit", "shapes-libm"):
    target = dst / "layout" / name
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(src / "layout" / name.split("-")[0], target)

def substitute(file, before, after):
    path = dst / "layout/shapes-libm" / file
    source = path.read_text()
    assert source.count(before) == 1
    path.write_text(source.replace(before, after))

substitute("Cargo.toml", 'name = "exact-layout-shapes"', 'name = "exact-layout-shapes-libm"')
substitute("Cargo.toml", "[dependencies]", '[dependencies]\nlibm = "=0.2.16"')
substitute("src/polygon.rs", "slope.hypot(1.)", "libm::hypot(slope, 1.)")
chord = "((radius - distance) * (radius + distance)).max(0.)"
substitute("src/geometry.rs", chord + ".sqrt()", f"libm::sqrt({chord})")
manifest = (src / "Cargo.toml").read_text()
package = manifest[manifest.index("[workspace.package]"):manifest.index("# ibex3")]
profile = manifest[manifest.index("[profile.release]"):manifest.index("# The wasm")]
(dst / "Cargo.toml").write_text(
    '[workspace]\nmembers = ["layout/shapes", "layout/shapes-libm", "layout/unit"]\nresolver = "2"\n'
    + package + profile
)
parts = (src / "Cargo.lock").read_text().split("[[package]]")
keep = [p for p in parts[1:] if p.split('"')[1] in ("exact-layout-shapes", "exact-layout-unit", "libm")]
assert len(keep) == 3 and 'version = "0.2.16"' in keep[-1]
keep.insert(1, keep[0].replace('exact-layout-shapes"', 'exact-layout-shapes-libm"')
            .replace(' "exact-layout-unit",', ' "exact-layout-unit",\n "libm",'))
(dst / "Cargo.lock").write_text("[[package]]".join([parts[0]] + keep))
flags = ["--offline", "--locked", "--release"]
subprocess.run(["cargo", "test", *flags, "-p", "exact-layout-shapes"], cwd=dst, check=True)
run = subprocess.run(["cargo", "build", *flags, "--workspace", "--message-format=json"],
                     cwd=dst, check=True, stdout=subprocess.PIPE, text=True)
artifacts = {}
for line in run.stdout.splitlines():
    m = json.loads(line)
    if m["reason"] == "compiler-artifact":
        for name in m["filenames"]:
            if name.endswith(".rlib"):
                artifacts[m["target"]["name"]] = name
assert set(artifacts) == {"exact_layout_unit", "exact_layout_shapes", "exact_layout_shapes_libm", "libm"}
(dst.parent / "rlibs.json").write_text(json.dumps(artifacts))

tests = (src / "layout/shapes/tests/exclusions.rs").read_text()
names = re.findall(r"#\[test\]\nfn (\w+)\(", tests)
assert len(names) == 7
(dst.parent / "fixtures.rs").write_text(
    tests.replace("#[test]", "") + "\npub fn run() {\n"
    + "".join(f'    super::fixture("{name}", {name});\n' for name in names) + "}\n"
)
