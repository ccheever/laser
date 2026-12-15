"""Keep declarations and tests verbatim. Never link the original trie bodies."""
import ast
import os
from pathlib import Path
import re
import shutil

root = Path(os.environ["TMPDIR"])
src = Path(os.environ["RUST_TREE"])
here = Path(__file__).resolve().parent
work = root / "integrated"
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
rom = (root / "tables.lsrk").read_text()
for prefix, kind, values in [
    ("SC", "Script", "SCRIPT"), ("GCB", "GraphemeBreakClass", "GRAPHEME"),
    ("INCB", "IndicConjunctBreak", "INCB"), ("BC", "BidiClass", "BIDI"),
    ("EA", "EastAsianWidth", "WIDTH"), ("LB", "LineBreakClass", "LINE_BREAK"),
]:
    variants = re.findall(rf"^const TT_{prefix}_(\w+): u32=(\d+)$", rom, re.M)
    assert variants and all(i == int(v) for i, (_, v) in enumerate(variants))
    names = ", ".join(name for name, _ in variants)
    types += f"property_enum!({kind}, {values}_VALUES, {len(variants)}, {names},);\n"


def literal(name):
    return ast.literal_eval(re.search(rf'^const TT_{name}: Slice\[u8\]=(b".*")$', rom, re.M)[1])


# Mirror the two immutable Script constants as typed storage for &'static.
# No lookup is evaluated here. K supplies the slice and each tag per call.
version = literal("UNICODE_VERSION").decode("ascii")
types += f'pub const UNICODE_VERSION: &str = "{version}";\n'
storage = literal("SCRIPT_VALUES") + literal("SCRIPT_EXT_SCRIPTS")
types += "static SCRIPT_ROM: &[Script] = &[" + ",".join(f"SCRIPT_VALUES[{i}]" for i in storage) + "];\n"
(out / "types.rs").write_text(types)
package = (src / "Cargo.toml").read_text().split("[workspace.package]")[1].split("\n\n")[0]
(work / "Cargo.toml").write_text(
    '[workspace]\nmembers = ["layout/api","layout/unit","text/engine","text/tables"]\n'
    'resolver = "2"\n[workspace.package]' + package + "\n")
