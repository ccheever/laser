"""Preserve public Rust enums, constants and tests. Replace executable bodies."""
from pathlib import Path
import subprocess
here = Path(__file__).parent/"adapter"


def apply(dest):
    root = dest/"kernel/style/src"
    # Deliver the public link event to K. Preserve the filter owner's handler.
    effects = root/"style/effects.rs"
    old = effects.read_text()
    assert old.count("pub fn link() {")==1
    effects.write_text(old.replace("pub fn link() {", "pub fn link() {\n    crate::clip::register();"))
    for name in ["corner","shape","clip"]:
        path = root/(name+".rs")
        old = path.read_text()
        data = (here/path.name).read_text()
        if name=="corner":
            prefix = old[:old.index("#[cfg(target_arch")]
            prefix += old[old.index("/// One corner's shape."):old.index("const ROUND:")]
            prefix += old[old.index("/// The row:"):old.index("impl Default for CornerShape")]
            abi=dest.parent/"abi"
            constants=dest.parent/"shape_constants"
            subprocess.run(["rustc","-O","--edition=2021",here.parent/"constants.rs","--extern",
                            "laser_style="+str(abi/"liblaser_style.rlib"),"-Lnative="+str(abi),"-o",constants],check=True)
            prefix += subprocess.check_output([constants],text=True)
        if name=="shape":
            prefix = old[:old.index("impl ShapeLength")]
            for typ in ("ShapeRadius","BasicShape"):
                start = old.rindex("#[derive",0,old.index("pub enum "+typ))
                prefix += old[start:old.index("\n}",start)+2]+"\n"
        if name=="clip":
            prefix = old[:old.index("use crate::shape")]
        path.write_text(prefix+"\n"+data+"\n"+old[old.index("#[cfg(test)]"):])
