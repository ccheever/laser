from pathlib import Path
import re

local = Path("export/oracle")


def prepare(c, stock):
    pass


def instrument(c, dst, example):
    # Keep the private oracle bodies intact in a separate example crate.
    root = dst.parents[1]
    inputs = set()
    for stem in ("export", "export_dials", "scale"):
        text = (root / f"tests/it/{stem}.rs").read_text()
        inputs.update(re.findall(r'"([^"\\\n]*(?:light|dark))"', text))
    c.write(dst/"contexts.rs", "&["+ ",".join('"'+s+'"' for s in sorted(inputs))+"]")
    path = dst/"export.rs"
    c.write(path,path.read_text()+'\npub(crate) use refs::named as sample_named;\n')
    path = dst/"export/refs.rs"
    c.write(path,path.read_text().replace("pub(super) fn named","pub(crate) fn named"))
    return example
