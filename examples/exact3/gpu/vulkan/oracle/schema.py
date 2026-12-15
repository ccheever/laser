"""Exercise every exchange field through two consumers of one sibling schema."""
from pathlib import Path
import re
import shutil


def generate(folder):
    folder.mkdir(exist_ok=True, parents=True)
    shutil.copyfile("shared.lsrk", folder/"shared.lsrk")
    rows = {}
    for line in Path("shared.lsrk").read_text().splitlines():
        if not line.strip() or line.startswith("//"):
            continue
        if line.startswith("pub record "):
            name = line[11:-1]
            assert name not in rows
            rows[name] = []
        else:
            field, ty = line.strip().split(": ")
            assert ty in {"u8","u32","u64","i32","i64"}
            rows[name].append((field,ty))
    imports = 'from "shared.lsrk" import '+", ".join(rows)+"\n"
    producer = [imports]
    consumer = [imports, 'from "producer.lsrk" import '+", ".join("gv_echo_"+n for n in rows)+"\n"]
    for name, fields in rows.items():
        producer.extend([f"pub fn gv_echo_{name}(row: {name}) -> {name}:","\treturn row\n"])
        values = [(field, str((1 << 33)+i if ty=="u64" else -i if ty[0]=="i" else i))
                  for i,(field,ty) in enumerate(fields,1)]
        args = ", ".join(f"{key}: {val}" for key,val in values)
        consumer += [f"pub fn test_gv_schema_{name}() -> bool:",
                     f"\tlet original={name}({args})",
                     f"\tlet copy=gv_echo_{name}(original)"]
        consumer += [f"\tif copy.{key}!={val}: return false" for key,val in values]
        consumer += ["\treturn true\n"]
    (folder/"producer.lsrk").write_text("\n".join(producer))
    (folder/"consumer.lsrk").write_text("\n".join(consumer))
    return dict(records=len(rows),fields=sum(map(len,rows.values())))
