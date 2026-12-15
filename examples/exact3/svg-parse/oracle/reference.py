"""Resolve Cargo outputs and prepare the second Rust reference in scratch."""
import json
import os
from pathlib import Path
import shutil

d = Path(os.environ["D"])
rust = Path(os.environ["R"])
out = d / "reference"
out.mkdir(exist_ok=True)
artifacts = [json.loads(line) for line in (d / "cargo.json").read_text().splitlines()]
schema, = [Path(a["out_dir"]) for a in artifacts if a["reason"] == "build-script-executed"
           and "exact-svg-parse@" in a["package_id"]]
assert (schema / "generated.rs").is_file()
(d / "schema-dir").write_text(str(schema))
manifest = Path("oracle/Cargo.toml").read_text().replace("RUST_TREE", str(rust))
(out / "Cargo.toml").write_text(manifest)
shutil.copyfile("oracle/Cargo.lock", out / "Cargo.lock")
shutil.copytree(rust / "svg-parse/src", out / "src", dirs_exist_ok=True)
for module, calls in {
    "path": [
        ("phi.sin_cos()", "libm::sincos(phi)", 1),
        ("dx.hypot(dy)", "libm::hypot(dx, dy)", 1),
        ("(dot / len).clamp(-1.0, 1.0).acos()", "libm::acos((dot / len).clamp(-1.0, 1.0))", 1),
        ("(step / 4.0).tan()", "libm::tan(step / 4.0)", 1),
        ("t.sin_cos()", "libm::sincos(t)", 2),
    ],
    "transform": [
        ("(deg as f64).to_radians().sin_cos()", "libm::sincos((deg as f64).to_radians())", 1),
        ("(d as f64).to_radians().tan()", "libm::tan((d as f64).to_radians())", 1),
    ],
}.items():
    src = out / "src" / (module + ".rs")
    text = src.read_text()
    for old, new, count in calls:
        assert text.count(old) == count
        text = text.replace(old, new)
    src.write_text(text)
