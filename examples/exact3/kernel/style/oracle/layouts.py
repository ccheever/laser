"""Exercise every frozen layout as an imported declaration with typed calls on both targets."""
from pathlib import Path
import re, shutil


def consumers(dest):
    dest.mkdir(parents=True,exist_ok=True)
    assert Path("shared/types.lsrk").read_bytes()==Path("types.lsrk").read_bytes()
    records = []
    imports = []
    for file in ("types.lsrk", "records.lsrk"):
        path = Path("shared")/file
        shutil.copy(path,dest)
        text = path.read_text()
        group = re.findall(r"(?m)^pub record (\w+):\n((?:\t\w+: \w+\n)+)",text)
        assert len(group)==text.count("pub record ")>0
        records.extend(group)
        imports.append(f'from "{file}" import '+", ".join(name for name,_ in group)+"\n")
    header = "".join(imports)
    parts = []
    bridge = []
    count = 0
    for i,(name,body) in enumerate(records):
        fields = re.findall(r"(\w+): (\w+)",body)
        args = []
        tests = []
        for field,ty in fields:
            count += 1
            value = -count if ty.startswith("i") else count + (1<<32 if ty=="u64" else 0)
            args.append(f"{field}: {value}")
            tests.append(f"v.{field}=={value}")
        bridge.append(f"pub fn ks_echo_{i}(v: {name}) -> {name}:\n\treturn v\n")
        parts.append(f"fn ks_probe_{i}() -> bool:\n\tlet v=ks_echo_{i}({name}("+", ".join(args)+"))\n\treturn "+" and ".join(tests)+"\n")
    checks = "".join(f"\tif not ks_probe_{i}(): return false\n" for i in range(len(records)))
    echoes = ", ".join(f"ks_echo_{i}" for i in range(len(records)))
    (dest/"echo.lsrk").write_text(header+"\n".join(bridge))
    (dest/"probe.lsrk").write_text(header+f'from "echo.lsrk" import {echoes}\n'+"\n".join(parts)+
                                  "\npub fn ks_all_records() -> bool:\n"+checks+"\treturn true\n")
    (dest/"layout.lsrk").write_text('''from "types.lsrk" import KsSpan
from "probe.lsrk" import ks_all_records
@export_abi
pub fn ks_import_probe() -> bool:
	let pair=KsSpan(first: 19, count: 23)
	return pair.first+pair.count==42 and ks_all_records()

pub fn test_layout() -> bool:
	return ks_import_probe()
''')
    return len(records),count
