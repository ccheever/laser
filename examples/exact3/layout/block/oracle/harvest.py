"""Run the embedded Rust fixture with a recording receiver and stock assertions."""
import os
import json
from pathlib import Path
import subprocess

tmp = Path(os.environ["TMPDIR"])
src = (tmp / "reference/layout/block/src/bands.rs").read_text()
code, fixture = src.split("#[cfg(test)]\n")
(tmp / "bands_source.rs").write_text(code.replace("//!", "//", 1))
fixture = fixture.replace("mod tests {", "pub mod tests {\n    use super::Trace as Bands;")
fixture = fixture.replace("#[test]\n    fn ", "pub fn ")
(tmp / "bands_fixture.rs").write_text(fixture)
r = tmp / "target-reference/release"
subprocess.run(["rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin",
                "-C", "codegen-units=1", *["-Ldependency="+p for p in json.loads((tmp/"deps.json").read_text())],
                "--extern", f"exact_layout={r}/libexact_layout.rlib",
                "--extern", f"exact_layout_block={r}/libexact_layout_block.rlib",
                "oracle/harvest.rs", "-o", tmp / "harvest"], check=True)
with (tmp / "vectors.txt").open("w") as dst:
    subprocess.run([tmp / "harvest"], stdout=dst, check=True)
