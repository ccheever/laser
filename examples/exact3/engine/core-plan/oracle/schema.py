"""Exercise imported records and signatures on native and wasm32."""
import shutil
from pathlib import Path


def schema_files(dest):
    decl = Path("types.lsrk")
    records = {}
    for line in decl.read_text().splitlines():
        if line.startswith("pub record "):
            name = line.split()[2].rstrip(":")
            if name in records:
                raise ValueError(f"duplicate shared declaration {name}")
            records[name] = []
        elif line.startswith("\t"):
            field, kind = line.strip().split(": ")
            if kind not in {"u8", "u32", "u64", "i32", "i64"}:
                raise ValueError(f"unsupported field {name}.{field}")
            records[name].append(field)
        elif line and not line.startswith("//"):
            raise ValueError(f"non-schema line {line!r}")
    dest.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(decl, dest / decl.name)
    for consumer, start in [("peer", 1), ("client", 101)]:
        lines = [f'from "types.lsrk" import {name}' for name in records]
        if consumer == "client":
            lines.append('from "peer.lsrk" import cp_peer')
            lines.extend(f'from "peer.lsrk" import cp_exchange_{i}' for i in range(len(records)))
        for n, (name, fields) in enumerate(records.items()):
            if consumer == "peer":
                lines.extend(["", f"pub fn cp_exchange_{n}(value: {name}) -> {name}:",
                              "\tfacets no_gc", "\treturn value"])
            expr = f"cp_exchange_{n}(original)" if consumer == "client" else "original"
            fields_with_values = [(f, (i + start + n) % 251) for i, f in enumerate(fields)]
            init = ", ".join(f"{f}: {v}" for f, v in fields_with_values)
            lines.extend(["", f"fn cp_{consumer}_{n}(ok: u32) -> u32:", "\tfacets no_gc",
                          f"\tlet original={name}({init})", f"\tlet copy={expr}"])
            lines.extend(f"\tif copy.{f}!={v}: return 0" for f, v in fields_with_values)
            lines.append("\treturn ok")
        lines.extend(["", f"pub fn cp_{consumer}(input: u32) -> u32:", "\tfacets no_gc",
                      "\tvar answer=" + ("cp_peer(input)" if consumer == "client" else "input")])
        lines.extend(f"\tanswer=cp_{consumer}_{n}(answer)" for n in range(len(records)))
        lines.append("\treturn answer")
        if consumer == "client":
            lines += ["", "pub fn test_cp_imports() -> bool:", "\tfacets no_gc",
                      "\treturn cp_client(217038)==217038"]
        (dest / f"{consumer}.lsrk").write_text("\n".join(lines) + "\n")
    return dict(records=len(records), fields=sum(map(len, records.values())), consumers=2)
