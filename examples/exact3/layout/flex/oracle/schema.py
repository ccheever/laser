"""Exercise every public record and field without concatenating any source."""
import hashlib
import json
from pathlib import Path
import re
import shutil
from workspace import LASER, OUT, run


def probe():
    folder = OUT / "siblings"
    folder.mkdir(exist_ok=True)
    schema = Path("shared.lsrk")
    shutil.copyfile(schema, folder / schema.name)
    records = re.findall(r"^pub record (\w+):\n((?:\t.+\n)+)", schema.read_text(), re.M)
    assert len(records) == len(re.findall(r"^(?:pub )?record ", schema.read_text(), re.M))
    names, methods = [], []
    total = 0
    fields = 0
    for name, body in records:
        names.append(name)
        keys = re.findall(r"^\t(\w+): (?:i32|u32|u64|i64|u8)$", body, re.M)
        assert len(keys) == len(body.splitlines()) > 0
        args = ", ".join(f"{key}: {i}" for i, key in enumerate(keys, 1))
        terms = "+%".join("as_u32(v." + key + ")" for key in keys)
        methods.append(f"fn read_{name}() -> u32:\n\tfacets no_gc\n\tlet v={name}({args})\n\treturn {terms}\n")
        total += sum(range(1, len(keys)+1))
        fields += len(keys)
    calls = "+%".join("read_" + name + "()" for name in names)
    source = 'from "shared.lsrk" import ' + ", ".join(names) + "\n\n"
    source += "\n".join(methods) + f"\npub fn main() -> u32:\n\tfacets no_gc\n\treturn {calls}\n"
    (folder / "reader.lsrk").write_text(source)
    cmd = ["run", "reader.lsrk", "--entry", "main", "--release"]
    res = run(LASER, *cmd, cwd=folder, log="schema-run.log")
    assert int(res.stdout.strip()) == total, res.stdout
    test = "fn test_fx_fields() -> bool:\n\tfacets no_gc\n\treturn main()==" + str(total) + "\n"
    (folder / "tests.lsrk").write_text(source + "\n" + test)
    tests = json.loads(run(LASER, "test", "tests.lsrk", "--json", cwd=folder, log="schema-tests.log").stdout)
    assert tests["ok"] and tests["passed"] == 1
    assert tests["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    print(f"imported {len(records)} records, read {fields} fields, sum {total}")
    return dict(command="laser " + " ".join(cmd), records=names, fields=fields,
                test="laser test tests.lsrk --json", arms=tests["arms"], passed=1,
                sum=total, sha256=hashlib.sha256(schema.read_bytes()).hexdigest())


def projection_source():
    """Build an API caller using the actual nested types and no Rust adapter."""
    from geo_gate import source
    types = Path("vendor/layout/api/shared.lsrk").read_text()
    records = dict(re.findall(r"^record (\w+):\n((?:\t.+\n)+)", types, re.M))
    helpers = {}

    def zero(t):
        if t == "bool":
            return "false"
        if t in ("f32", "f64"):
            return "0.0"
        if t in ("u8", "i32", "u32", "i64", "u64"):
            return "0"
        if t not in helpers:
            fields = re.findall(r"^\t(\w+): (\w+)$", records[t], re.M)
            assert len(fields) == len(records[t].splitlines()) > 0
            args = ", ".join(f"{name}: {zero(ty)}" for name, ty in fields)
            helpers[t] = f"fn fx_zero_{t}() -> {t}:\n\treturn {t}({args})\n"
        return f"fx_zero_{t}()"

    zero("LaBoxStyle")
    zero("LaConstraintSpace")
    code = source() + Path("core/style.lsrk").read_text() + "\n".join(helpers.values())
    code += Path("oracle/projections.lsrk").read_text()
    return code


def projections():
    code = projection_source()
    (OUT / "projections.lsrk").write_text(code)
    args = ["test", "projections.lsrk", "--json"]
    result = json.loads(run(LASER, *args, log="projections.log").stdout)
    assert result["ok"] and result["passed"] == 2
    assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    return dict(command="laser " + " ".join(args), passed=result["passed"],
                arms=result["arms"], sha256=hashlib.sha256(code.encode()).hexdigest())


if __name__ == "__main__":
    print(json.dumps(probe()))
