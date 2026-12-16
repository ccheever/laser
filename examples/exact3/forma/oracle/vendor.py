"""Stage a sibling package for K consumers, using the actual parser."""
from pathlib import Path
import shutil
import sys
import production
import re
import faults


def kernel():
    """Keep the K checker and the functions reachable from its two inputs."""
    core = production.through("folding").replace("@export_abi\n", "")
    parts = sorted(Path("shared/probe").glob("*.lsrk"))
    glue = "\n".join(p.read_text() for p in parts)
    functions = faults.functions(core)
    calls = re.compile(r"\b(\w+)\s*\(")
    keep = set(calls.findall(glue)).intersection(functions)
    todo = list(keep)
    while todo:
        f = todo.pop()
        more = set(calls.findall(functions[f])).intersection(functions) - keep
        keep.update(more)
        todo.extend(more)
    core = faults.FUNCTION.sub(lambda m: m[0] if m[1] in keep else "", core)
    assert set(faults.functions(core)) == keep
    schema = Path("types.lsrk").read_text().replace("pub record", "record")
    assert core.startswith(schema)
    core = core[len(schema):]
    records = re.findall(r"^record (Forma\w+)", schema, re.M)
    used = sorted(set(records).intersection(re.findall(r"\bForma\w+", re.sub(r"//.*", "", core + glue))))
    imports = 'from "forma_types.lsrk" import ' + ", ".join(used) + "\n"
    return imports + core.replace("pub fn ", "fn ") + "\n" + glue + "\n"


def stage(dst, tests=False):
    dst.mkdir(exist_ok=True, parents=True)
    for path in Path("shared").glob("*.lsrk"):
        if tests or not path.name.startswith("test_"):
            shutil.copyfile(path, dst / path.name)
    shutil.copyfile("shared/vendor/base/digest.lsrk", dst / "digest.lsrk")
    shutil.copyfile("types.lsrk", dst / "forma_types.lsrk")
    (dst / "forma_probe_kernel.lsrk").write_text(kernel())
    schema = Path("types.lsrk").read_text().replace("pub record", "record")
    parser = production.library()
    assert parser.startswith(schema)
    (dst / "forma_parser.lsrk").write_text(
        'from "forma_types.lsrk" import FormaScan, FormaWork\n'+parser[len(schema):])


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("run from forma as python3 oracle/vendor.py <destination>")
    stage(Path(sys.argv[1]))
