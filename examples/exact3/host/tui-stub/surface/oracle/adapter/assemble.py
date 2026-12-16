"""Supply ABI declarations, host operations and K continuations only."""
from pathlib import Path
import re

adapter=Path("surface/oracle/adapter")


def install_surface(src, replace_between):
    path=src/"surface_js.rs"
    source=path.read_text()
    imports=source[source.index('use exact_terminal'):source.index('const OP_CAPABILITIES')]
    constants=re.findall(r"(?m)^const OP_PRESENT_\w+: u16 = \d+;",source)
    assert len(constants)==2 and "fn " not in imports
    parts=[imports,*constants]
    for name in ("frames","session","properties","creation","events","route"):
        text=(adapter/(name+".rs")).read_text()
        if name=="session":text=text.replace("&mut [u64; 2]","&mut [u64]")
        if name=="properties":text=text.replace('make_err(vm, &format!("out of memory allocating {what}"))','surface_error(vm,group)')
        parts.append(text)
    path.write_text("\n".join(parts))


def install_wire(src):
    path = src / "wire.rs"
    imports, marker, _ = path.read_text().partition("const MAX_DEPTH: usize = 64;")
    assert marker
    path.write_text(imports + "\n".join((adapter / name).read_text() for name in
                                         ("signature.rs", "args.rs", "conversion.rs")))
