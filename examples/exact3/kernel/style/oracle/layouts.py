"""Exercise every frozen layout as an imported declaration with typed calls on both targets."""
from pathlib import Path
import re, shutil


def consumers(dest):
    dest.mkdir(parents=True,exist_ok=True)
    assert Path("shared/types.lsrk").read_bytes()==Path("types.lsrk").read_bytes()
    shutil.copy("shared/types.lsrk",dest)
    records = re.findall(r"(?m)^pub record (\w+):\n((?:\t\w+: \w+\n)+)",Path("types.lsrk").read_text())
    assert len(records)==Path("types.lsrk").read_text().count("pub record ")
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
    names = ", ".join(name for name,_ in records)
    checks = "".join(f"\tif not ks_probe_{i}(): return false\n" for i in range(len(records)))
    echoes = ", ".join(f"ks_echo_{i}" for i in range(len(records)))
    (dest/"echo.lsrk").write_text(f'from "types.lsrk" import {names}\n'+"\n".join(bridge))
    (dest/"probe.lsrk").write_text(f'from "types.lsrk" import {names}\nfrom "echo.lsrk" import {echoes}\n'+"\n".join(parts)+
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
