"""Exercise the actual frozen record types across two sibling K modules."""
from pathlib import Path
import hashlib
import re


def generate(work):
    src = Path("shared.lsrk").read_text()
    records = {}
    for line in src.splitlines():
        if not line or line.startswith("//"):
            continue
        if line.startswith("pub record "):
            name = line.split()[2][:-1]
            assert name not in records, name
            fields = records[name] = []
        else:
            match = re.fullmatch(r"\t(\w+): (u32|u64|i64|i32|u8)", line)
            assert match, line
            fields.append(match.groups())
    assert records and all(records.values())
    header = 'from "shared.lsrk" import ' + ', '.join(records)
    names = ["gm_echo_" + n for n in records]
    provider = [header]
    consumer = [header, 'from "schema_peer.lsrk" import ' + ', '.join(names)]
    for i, (name, fields) in enumerate(records.items()):
        provider += [f"pub fn {names[i]}(value: {name}) -> {name}:", "\treturn value"]
        values = []
        for j, (field, ty) in enumerate(fields):
            bits = int(ty[1:])
            high = (1 << (bits-1)) if ty[0] == 'u' else -(1 << (bits-1))
            value = high + 1 + j
            values.append((field, value))
        args = ", ".join(f"{f}: {v}" for f,v in values)
        consumer += [f"pub fn test_gm_shared_{name}() -> bool:",
                     f"\tlet result={names[i]}({name}({args}))"]
        consumer.extend(f"\tif result.{f}!={v}: return false" for f,v in values)
        consumer.append("\treturn true")
    (work / "shared.lsrk").write_text(src)
    (work / "schema_peer.lsrk").write_text("\n".join(provider)+"\n")
    (work / "schema_test.lsrk").write_text("\n".join(consumer)+"\n")
    return dict(records=len(records), fields=sum(map(len,records.values())),
                sha256=hashlib.sha256(src.encode()).hexdigest())
