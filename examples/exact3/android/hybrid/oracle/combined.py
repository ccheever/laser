"""Release graph and checks, in the order of the published group manifest."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import shared

ROOT = Path.cwd()
WORK = Path(os.environ["TMPDIR"])
LASER = os.environ["LASER"]


def groups():
    with (ROOT / "GROUPS.tsv").open() as fp:
        return [r["group"] for r in csv.DictReader(fp, delimiter="\t")
                if (ROOT / r["group"]).is_dir()]


def inputs(group):
    folder = ROOT / group
    listing = folder / "join.txt"
    if listing.exists():
        for item in listing.read_text().splitlines():
            item = item.partition("#")[0].strip()
            if item:
                path = (folder / item).resolve()
                if not path.is_relative_to(ROOT) or path.suffix != ".lsrk":
                    raise ValueError(f"{group} has an invalid release input {item!r}")
                yield path
    else:
        for path in sorted(folder.glob("*.lsrk")):
            if not path.stem.endswith(("_test", "_tests")) and path.stem != "tests":
                yield path


def joined(work, landed):
    # The scene byte writer is private. All its consumers share one definition.
    paths = [ROOT / "vendor/scene/bytes.lsrk"]
    for group in landed:
        paths.extend(inputs(group))
    code = []
    seen = set()
    imports = {}
    local = {p.name for p in paths if p.name != "types.lsrk"}
    shared_types = (ROOT / "types.lsrk").read_bytes()
    sums = re.findall(rb"^pub sum (\w+):", shared_types, re.M)
    for path in paths:
        body = path.read_bytes()
        if path.parent.name=="base" and path.parent.parent.name=="vendor" and not os.getenv("KMUTATE_ROOT"):
            snapshots = sorted((ROOT/"../../base/snapshot").glob("[0-9][0-9][0-9]"))
            same = [d.name for d in snapshots if (d/path.name).is_file()
                    and (d/path.name).read_bytes()==body]
            print(path.relative_to(ROOT), "matches", same, flush=True)
            assert snapshots and snapshots[-1].name in same, path
        if path == ROOT / "navigation/vendor/route/project.lsrk":
            # The only route declaration entries_delta consumes.
            bit, = [l for l in body.splitlines() if l.startswith(b"const RT_PLACEHOLDER_VISIT_BIT:")]
            body = bit
        if body == shared_types or body in seen:
            continue
        seen.add(body)
        for line in body.decode().splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if not match:
                code.append(line)
                continue
            name, names = match.groups()
            if name in local:
                continue
            wanted = imports.setdefault(name, {})
            for symbol in names.split(","):
                wanted[symbol.strip()] = None
        code.append("")
    # A sum consumer needs the local definitions. Use one whole, unmodified
    # declaration file. Otherwise keep the flat record imports as siblings.
    if any(s.decode() in imports.get("types.lsrk", {}) or
           re.search(r"\b" + s.decode() + r"\b", "\n".join(code)) for s in sums):
        imports.pop("types.lsrk", None)
        code.insert(0, shared_types.decode())
    for module in imports:
        candidates = [ROOT / module, ROOT / "vendor/base" / module]
        candidates.extend(p.parent / module for p in paths if p.parent != ROOT / "vendor/scene")
        sources = {p.read_bytes() for p in candidates if p.is_file()}
        if len(sources) != 1 or Path(module).name != module:
            raise ValueError(f"unresolved or conflicting module {module} in {landed}")
        (work / module).write_bytes(sources.pop())
    headers = [f'from "{file}" import ' + ", ".join(names) for file, names in imports.items()]
    (work / "hybrid.lsrk").write_text("\n".join(headers + code) + "\n")
    return [str(p.relative_to(ROOT)) for p in paths]


def probe():
    result = {}
    for kind in ("record", "sum"):
        folder = WORK / "shared" / kind
        names = shared.generate(ROOT, folder, kind)
        entry = "probe.lsrk"
        if kind == "sum":
            # Use the same declarations, reader and cases with imports resolved.
            entry = "local.lsrk"
            (folder / entry).write_text("\n".join(
                line for f in ("types.lsrk", "reader.lsrk", "probe.lsrk")
                for line in (folder / f).read_text().splitlines() if not line.startswith("from ")))
        commands = []
        def run(*cmd):
            commands.append(" ".join(["$LASER", *cmd]))
            print("+", kind, *cmd, flush=True)
            out = subprocess.check_output([LASER, *cmd], cwd=folder, text=True)
            print(out, flush=True)
            return out
        out = run("test", entry)
        passed, total = map(int, re.search(r"(\d+)/(\d+) passed", out).groups())
        assert passed == total == len(names)
        for extra in (["--static-lib", "libprobe.a", "--emit-abi", "abi"],
                      ["--target=wasm32", "-o", "probe.wasm"]):
            run("build", entry, "--release", "--lean", *extra)
        result[kind] = dict(tests=passed, imports=kind=="record", names=names, commands=commands,
                            targets=["native","wasm32"])
    return result


def group_copy(group):
    # A group can regenerate its own evidence without editing a sibling's
    # tracked files. Keep the relative depth of the enclosing Exact3 tree.
    box = WORK / "checks" / group
    if box.exists():
        shutil.rmtree(box)
    base = box / "examples/exact3"
    parent = base / "android/hybrid"
    parent.mkdir(parents=True)
    for item in ROOT.parents[1].iterdir():
        if item.name != "android":
            (base / item.name).symlink_to(item)
    for path in ROOT.iterdir():
        if path.is_file():
            shutil.copy2(path, parent / path.name)
        elif path.name in (*groups(), "vendor", "oracle"):
            shutil.copytree(path, parent / path.name)
    return parent / group


def main():
    mode = sys.argv[1] if len(sys.argv)>1 else "check"
    landed = groups()
    print("Combined hybrid release", *landed, flush=True)
    info = {"order": landed, "checks": {}}
    failures = []
    try:
        info["shared"] = probe()
    except Exception as error:
        failures.append(f"shared declarations {error}")
    for group in landed:
        if group == "lead":
            cmd = [sys.executable, "oracle/check.py", mode]
            cwd = ROOT
        else:
            cwd = group_copy(group)
            cmd = ["bash", "./check.sh"]
            if mode == "audit" and group == "navigation":
                cmd.append("audit")
        print("+", group, *cmd, flush=True)
        if group != "lead":
            (cwd / "evidence.json").unlink(missing_ok=True)
        status = subprocess.run(cmd, cwd=cwd).returncode
        report = dict(command=" ".join(cmd[1:]), exit=status)
        info["checks"][group] = report
        if status:
            failures.append(f"{group} exited {status}")
        elif group != "lead":
            path = cwd / "evidence.json"
            if not path.is_file():
                failures.append(f"{group} did not regenerate evidence.json")
                continue
            evidence = json.loads(path.read_text())
            report["evidence"] = f"{group}/evidence.json"
            if group == "navigation":
                # Both the field and navigation groups belong to this lead.
                shutil.copyfile(path, ROOT / group / "evidence.json")
                if not info["checks"]["lead"]["exit"]:
                    program = ROOT / group / "oracle/wasm.js"
                    vectors = program.with_name("vectors.txt")
                    cmd = ["node", program, WORK / "fields.wasm", vectors]
                    count = int(subprocess.check_output(cmd, text=True))
                    assert count == evidence["vectors"]
                    report.update(joined_wasm=count, joined_command=(
                        "node navigation/oracle/wasm.js $WORK/fields.wasm navigation/oracle/vectors.txt"))
                report.update(vectors=evidence["vectors"], wasm=evidence["wasm"],
                              native=evidence["native"], faults=len(evidence["faults"]))
    if failures:
        raise SystemExit("\n".join(failures))
    path = ROOT / "evidence.json"
    data = json.loads(path.read_text())
    data["combined"] = info
    path.write_text(json.dumps(data, indent=2)+"\n")


if __name__ == "__main__":
    main()
