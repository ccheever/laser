"""Keep declarations and tests verbatim. Never link the original trie bodies."""
import os
from pathlib import Path
import re
import shutil

root = Path(os.environ["LANE_ROOT"])
src = root / "rust"
here = Path(__file__).resolve().parent
work = root / "scratch/integrated"
out = work / "text/tables/src"
out.mkdir(exist_ok=True, parents=True)
for crate in ("layout/api", "layout/unit", "text/engine", "text/tables/tests"):
    shutil.copytree(src / crate, work / crate, dirs_exist_ok=True)
shutil.copyfile(src / "text/tables/Cargo.toml", out.parent / "Cargo.toml")
lib = (src / "text/tables/src/lib.rs").read_text()
tests = lib[lib.index("#[cfg(test)]"):]
assert tests.count("#[test]") == 5
(out / "lib.rs").write_text((here / "lib.rs").read_text() + "\n" + tests)
types = lib[lib.index("macro_rules!"):lib.index("mod gen_bidi;")]
types = types.replace("pub(super) static", "const")
types += lib[lib.index("/// The direction"):lib.index("struct Packed")]
for path in sorted((src / "text/tables/src").glob("gen_*.rs")):
    types += "\n".join(re.findall(r"property_enum!\(.*?\);", path.read_text(), re.S)) + "\n"
assert types.count("property_enum!(") == 6
(out / "types.rs").write_text(types)
package = (src / "Cargo.toml").read_text().split("[workspace.package]")[1].split("\n\n")[0]
(work / "Cargo.toml").write_text(
    '[workspace]\nmembers = ["layout/api","layout/unit","text/engine","text/tables"]\n'
    'resolver = "2"\n[workspace.package]' + package + "\n")
