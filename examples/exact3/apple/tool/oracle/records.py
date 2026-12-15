"""Exercise every public field across an actual module boundary on both targets."""
import os
from pathlib import Path
import re
import shutil
import subprocess


def verify(work):
    work.mkdir(parents=True, exist_ok=True)
    shutil.copyfile("types.lsrk", work / "types.lsrk")
    records = {}
    for line in Path("types.lsrk").read_text().splitlines():
        if line.startswith("pub record "):
            current = line.split()[2].rstrip(":")
            records[current] = {}
        if line.startswith("\t"):
            key, width = line.strip().split(": ")
            records[current][key] = width
    names = list(records)
    checks = [f"at_check_{i}" for i in range(len(names))]
    changes = [f"at_edit_{i}" for i in range(len(names))]
    imports = 'from "types.lsrk" import ' + ", ".join(names)
    library = [imports]
    calls = [imports, 'from "observe.lsrk" import ' + ", ".join(checks + changes)]
    for i, (name, members) in enumerate(records.items()):
        values = {key: (i * 31 + j * 7) % 249 + 1 for j, key in enumerate(members)}
        args = ", ".join(f"{key}: {value}" for key, value in values.items())
        library.append(f"pub fn {checks[i]}(row: {name}) -> bool:")
        library.extend(f"\tif row.{key}!={value}: return false" for key, value in values.items())
        library.append("\treturn true\n")
        first = next(iter(members))
        library.extend([f"pub fn {changes[i]}(edit row: {name}) -> bool:",
                        f"\trow.{first}=0", "\treturn true\n"])
        calls.extend(["@export_abi", f"pub fn test_at_record_{i}() -> bool:",
                      f"\tvar row={name}({args})",
                      f"\tif not {checks[i]}(row: row): return false",
                      f"\tif not {changes[i]}(edit row:): return false"])
        calls.extend(f"\tif row.{key}!={0 if key == first else value}: return false"
                     for key, value in values.items())
        calls.append("\treturn true\n")
    (work / "observe.lsrk").write_text("\n".join(library))
    (work / "records.lsrk").write_text("\n".join(calls))
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    def run(cmd, file):
        p = subprocess.run(cmd, env=env, cwd=work, text=True, capture_output=True)
        log = p.stdout + p.stderr
        (work / file).write_text(log)
        if p.returncode:
            raise RuntimeError(log[:1300])
        return log
    native = run([env["LASER"], "test", "records.lsrk"], "native.log")
    passed, total = map(int, re.search(r"(\d+)/(\d+) passed", native).groups())
    if passed != total or total != len(names) or "3-arm parity" not in native:
        raise RuntimeError(native[:1000])
    run([env["LASER"], "build", "records.lsrk", "--release", "--lean",
         "--target=wasm32", "-o", "records.wasm"], "wasm.log")
    run(["node", str(Path("oracle/wasm.js").resolve()), "records.wasm", str(total)], "node.log")
    return dict(records=total, edited=total, fields=sum(map(len, records.values())), native=passed,
                wasm=total, commands=["laser test records.lsrk",
                    "laser build records.lsrk --release --lean --target=wasm32 -o records.wasm",
                    f"node oracle/wasm.js records.wasm {total}"])

if __name__ == "__main__":
    print(verify(Path(os.environ["AT_WORK"]) / "records"))
