"""Try an imported mutable row slice for every published Vulkan record."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess

from laser_report import check
from seams import inventory, sha


def generate(folder):
    files = [Path("shared.lsrk")]
    files.extend(Path("shared") / (unit + ".lsrk") for unit in inventory())
    records = {}
    imports = []
    for file in files:
        shutil.copyfile(file, folder / file.name)
        source = file.read_text()
        names = re.findall(r"^pub record (\w+):$", source, re.M)
        imports.append(f'from "{file.name}" import ' + ", ".join(names))
        for name in names:
            assert name not in records
            body = re.match(r"(?:\t\w+: \w+\n)+", source.split(f"pub record {name}:\n", 1)[1]).group()
            fields = [line.strip().split(": ") for line in body.splitlines()]
            assert fields and all(len(pair) == 2 for pair in fields), name
            records[name] = fields

    def make_row(name, path, checks):
        values = []
        for field, ty in records[name]:
            target = path + "." + field
            if ty in records:
                value = make_row(ty, target, checks)
            else:
                i = len(checks) + 1
                value = {"u32": str(i), "u64": str((1 << 33) + i),
                         "i32": str(-i), "f64": f"{i}.25"}[ty]
                checks.append((target, value))
            values.append(field + ": " + value)
        return name + "(" + ", ".join(values) + ")"

    writer = imports.copy()
    tests = imports + ['from "put_rows.lsrk" import ' + ", ".join("put_" + n for n in records)]
    leaves = 0
    for name in records:
        checks = []
        value = make_row(name, "after", checks)
        leaves += len(checks)
        writer.extend(["", f"pub fn put_{name}(edit rows: Slice[{name}], index: u32) -> bool:",
                       "\tif index>=rows.len: return false",
                       f"\trows[index]={value}", "\treturn true"])
        tests.extend(["", "@export_abi", f"pub fn test_row_{name}() -> bool:",
                      f"\tvar rows: FixedArray[{name},2]=fixed_new()",
                      f"\tif put_{name}(edit rows: rows.as_mut_slice(), index: 2): return false",
                      f"\tif not put_{name}(edit rows: rows.as_mut_slice(), index: 1): return false",
                      "\tlet before=rows[0]", "\tlet after=rows[1]"])
        for path, value in checks:
            zero = "0.0" if "." in value else "0"
            tests.append(f"\tif {path}!={value} or {path.replace('after.', 'before.', 1)}!={zero}: return false")
        tests.append("\treturn true")
    (folder / "put_rows.lsrk").write_text("\n".join(writer) + "\n")
    (folder / "row_tests.lsrk").write_text("\n".join(tests) + "\n")
    return dict(records=len(records), fields=sum(map(len, records.values())), leaves=leaves,
                sources={str(f): sha(f) for f in files}, writer=sha(folder / "put_rows.lsrk"),
                tests_sha256=sha(folder / "row_tests.lsrk"))


def verify(folder, unit, data, expected, evidence):
    laser = os.environ["LASER"]
    commands = []

    def run(args, name):
        result = subprocess.run(args, text=True, cwd=folder, capture_output=True)
        (folder / (name + ".log")).write_text(result.stdout + result.stderr)
        commands.append(dict(command=" ".join(args).replace(laser, "$LASER"), exit=result.returncode))
        if result.returncode:
            raise SystemExit((result.stdout + result.stderr)[:1800])
        return result.stdout

    file = unit + ".lsrk"
    report = check(json.loads(run([laser, "test", file, "--json"], "native")), file)
    assert report["passed"] == expected
    for target in ("native64", "wasm32"):
        out = run([laser, "build", file, "--target=" + target, "--release", "--lean"], target)
        data[target + "_lean"] = list(map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups()))
    shutil.copyfile("oracle/wasm.cjs", folder / "wasm.cjs")
    wasm = int(run(["node", "wasm.cjs", unit + ".wasm"], "node"))
    assert wasm == report["passed"]
    data.update(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"], tests=wasm,
                arms=report["arms"], wasm=wasm, commands=commands)
    Path(evidence).write_text(json.dumps(data, indent=2) + "\n")
    print("Verified", unit, "on all four builds,", wasm, "tests", flush=True)


def main():
    base = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    folder = base / "vulkan_rows"
    folder.mkdir(exist_ok=True, parents=True)
    data = generate(folder)
    verify(folder, "row_tests", data, data["records"], "row-evidence.json")

    # Keep the device graph separate from the historical device and
    # manifest snapshots embedded in the aggregate production source.
    folder = base / "vulkan_device_rows"
    folder.mkdir(exist_ok=True, parents=True)
    sources = [Path("oracle/device_rows.lsrk")]
    for unit in ("command", "handle", "shader_key"):
        file = Path("vendor/device/shared") / (unit + ".lsrk")
        assert file.read_bytes() == (Path("../device/shared") / file.name).read_bytes(), file
        sources.append(file)
    sources.extend(Path("shared") / (name + ".lsrk") for name in ("shader", "objects", "format_properties"))
    for file in sources:
        shutil.copyfile(file, folder / file.name)
    data = dict(sources={str(f): sha(f) for f in sources})
    verify(folder, "device_rows", data, 2, "device-row-evidence.json")


if __name__ == "__main__":
    main()
