"""Run the shared interfaces as actual sibling modules, including on Wasm."""
import hashlib
import json
from pathlib import Path
import re
import shutil
import sys
from workspace import HERE, LASER, OUT, run


def paths():
    return [Path("shared", p) for p in Path("shared/SOURCES").read_text().splitlines()]


def api_files(name):
    if name=="provider":
        return api_files("solver")+[Path("shared/solver.lsrk")]+[
            Path("vendor/layout/api/shared", stem+".lsrk") for stem in ("frames", "factories", "solvers")]
    if name=="flow":
        return [Path("vendor/layout/api/shared.lsrk")]
    if name=="solver":
        return [Path("vendor/layout/api/shared.lsrk"), Path("vendor/layout/api/core/types.lsrk"),
                Path("frame/state.lsrk")]
    if name=="factory":
        return [Path("vendor/layout/api/shared.lsrk"), Path("vendor/layout/api/tree/children.lsrk")]
    return []


def check(name, mutation=False):
    work = (HERE if mutation else OUT) / ("borrow-" + name)
    work.mkdir(exist_ok=True)
    root = "test_" + name
    files = [Path("shared", name+".lsrk"), Path("shared", root+".lsrk")]
    if any('from "shared.lsrk"' in p.read_text() for p in files):
        files.insert(0, Path("shared.lsrk"))
    for path in files:
        shutil.copyfile(path, work / path.name)
    api = api_files(name)
    modules = [p.stem for p in files]
    if name=="flow":
        # LaOutOfFlow is private to the joined layout/api module.
        (work/(root+".lsrk")).write_bytes(b"\n".join(p.read_bytes() for p in api+files))
        modules = [root]
    elif name in ("solver","provider"):
        schema, types, state = (p.read_text() for p in api[:3])
        start = types.index("fn la_writing_mode_is_unsupported(")
        support = types[start:].split("\n\n", 1)[0]
        solver=files[-2]
        if name=="provider":
            solver=api[3]
            modules.append("solver")
            for p in api[4:]:
                shutil.copyfile(p, work/p.name)
                modules.append(p.stem)
        (work/"solver.lsrk").write_text("\n".join([solver.read_text(),schema,support,state]))
    elif api:
        # The API cursor implementation uses its crate-private LaNodeKey.
        # Stage one owner module from both upstream files, byte for byte.
        (work/"child_api.lsrk").write_bytes(b"\n".join(p.read_bytes() for p in api))
        modules.append("child_api")
    result = dict(sha256={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files+api})
    cmd = [LASER, "build", root+".lsrk", "--release", "--lean", "--json"]
    exports = re.findall(r"@export_abi\nfn (fx_\w+)\(", files[-1].read_text())
    assert exports
    for target in (["wasm32"] if mutation else ["wasm32", "native64"]):
        args = ["--wasm-export", "laser_"+exports[0]]
        for export in exports[1:]:
            args.extend(["--wasm-export", "laser_"+export])
        if target=="native64":
            args = ["--emit-abi", "."]
        data = json.loads(run(*cmd, "--target="+target, *args, cwd=work).stdout)
        assert data["ok"] and data["verification_mode"]=="lean4"
        if target=="wasm32":
            run("node", HERE/"shared"/(name+".mjs"), cwd=work)
        else:
            assert data.get("modules", 1)==len(modules)
            run("clang", "-O3", "-std=c11", "-ffp-contract=off", "-I.",
                *(m+".c" for m in modules), HERE/"shared"/(name+".c"), "-o", "probe", cwd=work)
            run("./probe", cwd=work)
            t = json.loads(run(LASER, "test", root+".lsrk", "--json", cwd=work).stdout)
            assert t["ok"] and t["passed"] and t["arms"]==["native-o3","native-asan-ubsan","pilot"]
            result["tests"] = t["passed"]
        result[target] = dict(approved=data["lean_approved"], total=data["lean_total"], exports=exports)
    print("checked", name, result, flush=True)
    return result


if __name__=="__main__":
    check(sys.argv[1], "--mutant" in sys.argv)
