"""Generate two independent consumers of the published hybrid declarations."""
import re
import shutil
from pathlib import Path


def generate(root, work, kind="record"):
    work.mkdir(parents=True, exist_ok=True)
    types = root / "types.lsrk"
    shutil.copyfile(types, work / types.name)
    defs = re.findall(r"^pub " + kind + r" (\w+):\n((?:\t[^\n]+\n)+)", types.read_text(), re.M)
    assert defs
    names = [name for name, _ in defs]
    imports = 'from "types.lsrk" import ' + ", ".join(names)
    readers = [imports]
    checks = [imports, 'from "reader.lsrk" import ' + ", ".join("ah_read_" + n for n in names)]
    for name, body in defs:
        fields = [line.strip().split(":")[0] for line in body.splitlines()]
        readers.append(f"pub fn ah_read_{name}(value: {name}) -> bool:")
        checks.append(f"pub fn test_ah_import_{name}() -> bool:")
        if kind == "record":
            args = ", ".join(f"{key}: {i}" for i, key in enumerate(fields, 1))
            checks.append(f"\treturn ah_read_{name}({name}({args}))")
            for i, key in enumerate(fields, 1):
                readers.append(f"\tif value.{key}!={i}: return false")
            readers.append("\treturn true")
        else:
            readers.append("\tmatch value:")
            for tag in fields:
                readers.append(f"\t\t{name}.{tag}: return true")
                checks.append(f"\tif not ah_read_{name}({name}.{tag}): return false")
            checks.append("\treturn true")
    (work / "reader.lsrk").write_text("\n".join(readers)+"\n")
    (work / "probe.lsrk").write_text("\n".join(checks)+"\n")
    return names
