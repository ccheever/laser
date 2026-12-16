"""Release graph and checks, in the order of the published group manifest."""
from concurrent.futures import ThreadPoolExecutor
import csv
import json
import os
import platform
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


def validate_coverage(landed):
    import check
    ledgers = {ROOT / group / "coverage.csv" for group in landed}
    actual = set(ROOT.rglob("coverage.csv"))
    if actual != ledgers:
        raise ValueError(f"unexpected or missing group ledgers: {actual ^ ledgers}")
    return check.assignments()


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
                if path == ROOT / "media/vendor/color/platform_x86_64.lsrk" and platform.machine() not in ("x86_64", "AMD64"):
                    path = path.with_name("platform.lsrk")
                yield path
    else:
        for path in sorted(folder.glob("*.lsrk")):
            if not path.stem.endswith(("_test", "_tests")) and path.stem != "tests":
                if path == ROOT / "media/vendor/color/platform_x86_64.lsrk" and platform.machine() not in ("x86_64", "AMD64"):
                    path = path.with_name("platform.lsrk")
                yield path


def joined(work, landed):
    # The scene byte writer is private. All its consumers share one definition.
    paths = [ROOT / "vendor/scene/bytes.lsrk"]
    if "media" in landed:
        # SVG certifies no_alloc along the complete UTF-8 call graph.
        paths.append(ROOT / "vendor/base/text.lsrk")
    for group in landed:
        paths.extend(inputs(group))
    code = []
    if ROOT / "shared/error_api.lsrk" in paths:
        import runpy
        provider = runpy.run_path(str(ROOT / "shared/oracle/labels.py"))
        code.append(provider["labels"](ROOT))
    if ROOT / "shared/arm_api.lsrk" in paths:
        import runpy
        provider = runpy.run_path(str(ROOT / "shared/oracle/deadline.py"))
        code.append(provider["declaration"](ROOT))
    for kind in ("commits","haptics"):
        if ROOT / f"shared/{kind}_api.lsrk" in paths:
            import runpy
            provider = runpy.run_path(str(ROOT / "shared/oracle/motiontype.py"))
            code.append(provider["declaration"](ROOT,kind))
    seen = set()
    imports = {}
    local = {p.name for p in paths if p.name != "types.lsrk"}
    shared_types = (ROOT / "types.lsrk").read_bytes()
    sums = re.findall(rb"^pub sum (\w+):", shared_types, re.M)
    if not os.getenv("KMUTATE_ROOT"):
        snapshots = sorted((ROOT/"../../base/snapshot").glob("[0-9][0-9][0-9]"))
        for folder in [ROOT, *(ROOT/group for group in landed)]:
            base = folder/"vendor/base"
            for vendor in sorted(base.rglob("*.lsrk")):
                name = vendor.relative_to(base)
                same = [d.name for d in snapshots if (d/name).is_file()
                        and (d/name).read_bytes()==vendor.read_bytes()]
                print(vendor.relative_to(ROOT), "matches", same, flush=True)
                assert snapshots and snapshots[-1].name in same, vendor
    for path in paths:
        body = path.read_bytes()
        if path == ROOT / "navigation/vendor/route/project.lsrk":
            # The only route declaration entries_delta consumes.
            bit, = [l for l in body.splitlines() if l.startswith(b"const RT_PLACEHOLDER_VISIT_BIT:")]
            body = bit
        # Symbol lookup uses only the schema suffix test. SVG segment
        # storage needs the transform module's short-buffer marker.
        if path == ROOT / "media/vendor/schema/numbers.lsrk":
            body = body[body.index(b"fn sc_suffix("):]
        if path == ROOT / "media/vendor/svg/transform.lsrk":
            body, = [l for l in body.splitlines() if l.startswith(b"const SVG_FULL:")]
        if path == ROOT / "session/vendor/engine/core-link/predicates.lsrk":
            # Use only the two complete predicates over numeric bindings.
            body = body[body.index(b"// A binding word"):body.index(b"// The same direct-literal")]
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
        # Only the frozen hybrid declarations are imported by that name.
        # Vendored schema/types.lsrk is already joined as a private input.
        if module!="types.lsrk":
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
        elif path.name in (*groups(), "vendor", "oracle", "shared"):
            shutil.copytree(path, parent / path.name)
    return parent / group


def execute_groups(landed, mode, cache):
    # Every reader sees the same source revision, before any evidence
    # is collected. Two groups can overlap K replay with a Rust build.
    # The package lease still serializes all access to the Cargo tree.
    joined_key = cache.key("joined", joined, landed) if cache else None
    jobs = [("joined", [sys.executable, "oracle/check.py", mode], ROOT, joined_key)]
    for group in landed:
        cwd = group_copy(group)
        cmd = ["bash", "./check.sh"]
        if mode == "audit" and (group in ("lead", "navigation") or "oracle/group.py" in (cwd/"check.sh").read_text()):
            cmd.append("audit")
        (cwd / "evidence.json").unlink(missing_ok=True)
        key = cache.key(group, joined, landed) if cache else None
        jobs.append((group,cmd,cwd,key))

    def execute(job):
        group,cmd,cwd,key=job
        if key and (group != "joined" or cache.restore(key+".wasm", WORK/"fields.wasm")) and cache.restore(key, cwd/"evidence.json"):
            print("+ identical inputs", group, key, flush=True)
            return group,cmd,cwd,0,key,True
        print("+", group, *cmd, flush=True)
        return group,cmd,cwd,subprocess.run(cmd,cwd=cwd).returncode,key,False

    with ThreadPoolExecutor(max_workers=1 if os.getenv('AH_SERIAL') else 2) as pool:
        yield from pool.map(execute,jobs)


def main():
    mode = sys.argv[1] if len(sys.argv)>1 else "check"
    cache = None
    if mode == "incremental":
        from independent import Independent
        cache = Independent(ROOT, WORK)
        mode = "check"
    landed = groups()
    assignment = validate_coverage(landed)
    print("Combined hybrid release", *landed, flush=True)
    with (ROOT / "GROUPS.tsv").open() as manifest:
        owned = {r["group"] for r in csv.DictReader(manifest,delimiter="\t")
                 if r["state"] in ("done","lead")}
    info = {"order": landed, "checks": {}}
    failures = []
    try:
        info["shared"] = probe()
    except Exception as error:
        failures.append(f"shared declarations {error}")
    for group,cmd,cwd,status,key,reused in execute_groups(landed,mode,cache):
        report = dict(command=" ".join(cmd[1:]), exit=status)
        if group == "joined":
            info["joined"] = report
        else:
            info["checks"][group] = report
        if status:
            failures.append(f"{group} exited {status}")
        elif group == "joined":
            if key:
                if not reused:
                    cache.save(key+".wasm", WORK/"fields.wasm")
                    cache.save(key, ROOT/"evidence.json")
                report.update(input_sha256=key, reused=reused)
        else:
            path = cwd / "evidence.json"
            if not path.is_file():
                failures.append(f"{group} did not regenerate evidence.json")
                continue
            evidence = json.loads(path.read_text())
            for name, pin in (("compiler", "K_PIN"), ("exact3", "EXACT3_PIN")):
                if evidence.get(name) != os.environ[pin]:
                    failures.append(f"{group} has stale {name} evidence")
            report["evidence"] = f"{group}/evidence.json"
            if key:
                if not reused:
                    cache.save(key, path)
                report.update(input_sha256=key, reused=reused)
            # Every landed group is verified in isolation. Keep its result
            # in the parent receipt without writing into a staffed group.
            if group in owned:
                shutil.copyfile(path, ROOT / group / "evidence.json")
            report.update(rung1=evidence["rung1"],
                          bypasses=len(evidence.get("adapter",{}).get("bypass_refused",[])))
            if "oracle/group.py" in (cwd/"check.sh").read_text():
                report.update(vectors=evidence["replay"]["vectors"],wasm=evidence["wasm"],
                              native=evidence["native"],faults=len(evidence["faults"]))
            if group == "lead":
                fields = evidence["rung2"]
                report.update(vectors=sum(fields["vectors"].values()), wasm=fields["wasm"],
                              native=evidence["native"], faults=len(evidence["directed"]),
                              bypasses=len(evidence["integration"]["bypass_refused"]),
                              cases=evidence["cases"])
            if group == "navigation":
                if not info["joined"]["exit"]:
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
    cmd = ["bash", "./shared/check.sh"]
    if mode == "audit":
        cmd.append("audit")
    shared_path = WORK/"shared/check/evidence.json"
    shared_path.parent.mkdir(parents=True, exist_ok=True)
    shared_key = cache.key("shared", joined, landed) if cache else None
    restored = bool(shared_key and cache.restore(shared_key, shared_path))
    if not restored:
        subprocess.run(cmd, cwd=ROOT, check=True)
        if shared_key:
            cache.save(shared_key, shared_path)
    info["shared_run"] = dict(command=" ".join(cmd), reused=restored, input_sha256=shared_key)
    shared_report = json.loads(shared_path.read_text())
    assert shared_report["compiler"] == os.environ["K_PIN"]
    assert shared_report["exact3"] == os.environ["EXACT3_PIN"]
    info["seams"] = shared_report
    path = ROOT / "evidence.json"
    data = json.loads(path.read_text())
    assert data["compiler"] == os.environ["K_PIN"] and data["exact3"] == os.environ["EXACT3_PIN"]
    if info["joined"].get("reused"):
        data["assignment"] = assignment
    else:
        assert data["assignment"] == json.loads(json.dumps(assignment))
    data["combined"] = info
    path.write_text(json.dumps(data, indent=2)+"\n")


if __name__ == "__main__":
    main()
