"""Pass every state header between independent K consumers, without a join."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def generate(folder, work):
    modules = []
    records = {}
    for path in sorted(folder.glob("*.lsrk")):
        source = path.read_text()
        names = []
        for name, body in re.findall(r"^pub record (\w+):\n((?:\t[^\n]+\n)+)", source, re.M):
            assert name not in records
            names.append(name)
            records[name] = [row.strip().split(": ") for row in body.splitlines()]
        assert len(names) == source.count("pub record ")
        if names:
            modules.append(f'from "{path.name}" import ' + ", ".join(names))
            shutil.copyfile(path, work / path.name)

    # Construct nested values in the caller and compare their individual
    # fields in the reader, without generating a second declaration.
    def sample(kind, expression, conditions):
        if kind in records:
            args = []
            for key, child in records[kind]:
                value = sample(child, expression + "." + key, conditions)
                args.append(f"{key}: {value}")
            return f"{kind}(" + ", ".join(args) + ")"
        assert kind in ("bool", "u32", "u64"), kind
        value = "true" if kind == "bool" else str(len(conditions) + 1)
        conditions.append(f"\tif {expression}!={value}: return false")
        return value

    reader = list(modules)
    checks = modules + ['from "consumer.lsrk" import ' +
                        ", ".join("ah_read_" + name for name in records)]
    for name in records:
        conditions = []
        row = sample(name, "row", conditions)
        reader.append(f"pub fn ah_read_{name}(row: {name}) -> bool:")
        reader.extend(conditions)
        reader.append("\treturn true")
        checks.append("@export_abi")
        checks.append(f"pub fn test_ah_import_{name}() -> bool:")
        checks.append(f"\treturn ah_read_{name}({row})")
    (work / "consumer.lsrk").write_text("\n".join(reader) + "\n")
    (work / "headers.lsrk").write_text("\n".join(checks) + "\n")
    return list(records)


def verify(root, directory):
    commands = []
    with tempfile.TemporaryDirectory(dir=directory) as tmp:
        names = generate(root / "shared", Path(tmp))

        def run(*args):
            commands.append(" ".join(["$LASER", *args]))
            print("+ headers", *args, flush=True)
            return subprocess.check_output([os.environ["LASER"], *args], cwd=tmp, text=True)

        entry = "headers.lsrk"
        result = json.loads(run("test", entry, "--json"))
        assert result["ok"] and not result["entry_errors"]
        assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
        one, = result["entries"]
        assert one["path"] == entry and one["status"] == "complete"
        assert all(t["status"] == "passed" for t in one["tests"])
        assert len(one["tests"]) == result["passed"] == len(names) > 0
        lean = {}
        for target, flags in (("native", ["--static-lib", "libheaders.a"]),
                              ("wasm32", ["--target=wasm32", "-o", "cases.wasm"])):
            out = run("build", entry, "--release", "--lean", *flags)
            approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
            lean[target] = dict(approved=approved, residual=total - approved)
        program = "shared/oracle/tests.js"
        commands.append("node $ROOT/" + program)
        wasm = int(subprocess.check_output(["node", root / program], cwd=tmp, text=True))
        assert wasm == len(names)
        return dict(names=names, tests=result["passed"], arms=result["arms"],
                    wasm=wasm, lean=lean, commands=commands)


if __name__ == "__main__":
    print(verify(Path.cwd(), os.environ.get("TMPDIR")))
