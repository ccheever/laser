"""Lend the same catalogue to the original Checks closure and the real adapter."""
from pathlib import Path
import os
import re
import shutil


def reference():
    gpu = Path(os.environ["RUST_TREE"]) / "gpu"
    shader = (gpu / "device/src/shader.rs").read_text()
    start = shader.rindex("#[derive(", 0, shader.index("pub struct ShaderKey("))
    key = shader[start:shader.index("impl Wire for ShaderKey")]
    metal = (gpu / "metal/src/lib.rs").read_text()
    start = metal.index("            match layouts {", metal.index("    fn checks<'a>"))
    lookup = metal[start:metal.index("            .map(|(variant, _)| variant)", start)]
    lookup, count = re.subn(r"self\s*\.shaders", "shaders", lookup)
    assert count == 2
    return key + """
use std::collections::BTreeMap;
fn stock_variant<'a, V>(
    shaders: &'a BTreeMap<(ShaderKey, [u8; 32]), V>,
    key: ShaderKey,
    layouts: Option<&[u8; 32]>,
) -> Option<&'a V> {
""" + lookup + "}\n"


def stage(trial):
    for path in ("shared/rows", "shared/gm_keys", "shared/gm_visitors", "pacing/gm_pacing"):
        shutil.copyfile(Path("..", path+".lsrk"), trial/(Path(path).name+".lsrk"))
    link = trial / "link.lsrk"
    link.write_text('from "gm_keys.lsrk" import gm_library_key\n'
                    'from "gm_visitors.lsrk" import gm_variant_find\n' + link.read_text() + """
pub fn gm_validation_lookup(shader, layout: Slice[u8], edit dst: Slice[u8]) -> u32:
\tfacets fuel
\tif gm_library_key(shader:,layout:,edit dst:)==0: return 0xffffffff
\treturn gm_variant_find(keys: dst.take(64),shader:,layout:)
""")


def verify(work, trial, laser, run, adapter):
    run([laser, "build", trial/"link.lsrk", "--release", "--lean", "--emit-abi",
         trial/"abi", "--static-lib", trial/"libvariants.a"], "variant-build.log")
    path = work/"compare.rs"
    source = Path("oracle/variants.rs").read_text()
    path.write_text(source.replace("// REFERENCE", reference()).replace("// ADAPTER", adapter))
    run(["rustc", "--edition=2024", "-O", "-Awarnings", path, "-L", trial, "-lstatic=variants",
         "-o", work/"compare"], "variant-compile.log")
    return int(run([work/"compare"], "variant-compare.log"))
