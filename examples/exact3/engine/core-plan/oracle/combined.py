"""One definition of every shared record and one writer per group."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

from pins import pins
import parity_report
from schema import imported_owner, loan_files, schema_files
from trace import join

ROOT = Path.cwd()
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
TARGET.mkdir(parents=True, exist_ok=True)
LASER = os.environ["LASER"]


def evidence_text(data, work):
    # A group's compiler diagnostics can include its scratch build
    # script directory, including paths under the unexpanded symlink.
    text = json.dumps(data, indent=2)
    roots = {str(work): "$BUILD", str(TARGET): "$CARGO_TARGET_DIR",
             os.environ["CARGO_TARGET_DIR"]: "$CARGO_TARGET_DIR",
             str(ROOT): "$PORT", LASER: "$LASER"}
    if os.environ.get("RUST_TREE"):
        rust = Path(os.environ["RUST_TREE"])
        roots.update({str(rust): "$RUST_TREE", str(rust.resolve()): "$RUST_TREE"})
    for path in sorted(roots, key=len, reverse=True):
        text = text.replace(json.dumps(path)[1:-1], roots[path])
    return text + "\n"


def groups():
    with Path("GROUPS.tsv").open() as stream:
        table = csv.DictReader(stream, delimiter="\t")
        assert table.fieldnames == ["group", "paths", "needs", "ready", "state"]
        rows = list(table)
    with Path("inventory.tsv").open() as stream:
        sizes = {r["rust_path"]: int(r["rust_lines"]) for r in csv.DictReader(stream, delimiter="\t")}
    assigned, earlier = [], set()
    for r in rows:
        group = r["group"]
        paths = r["paths"].split(",")
        assert re.fullmatch("[a-z0-9_]+", group) and group not in earlier, group
        assert set(r["needs"].split(",")) - {"-"} <= earlier, group
        assert r["ready"] in ("yes", "no") and r["state"] in ("open", "lead", "done")
        assert 800 <= sum(sizes[p] for p in paths) <= 6000, group
        assigned.extend(paths)
        earlier.add(group)
    assert Counter(assigned) == Counter(sizes.keys())
    return [r["group"] for r in rows if Path(r["group"]).is_dir()]


def group_base(landed, base):
    """Report each matching published snapshot, including versioned group paths."""
    snapshots = sorted((base / "snapshot").glob("[0-9][0-9][0-9]"))
    if not snapshots:
        raise ValueError(f"no base snapshots in {base}")
    copies = {}
    for group in landed:
        root = Path(group, "vendor/base")
        for path in sorted(root.rglob("*.lsrk")):
            name = path.relative_to(root)
            if name.parts[0].isdigit():
                name = Path(*name.parts[1:])
            source = path.read_bytes()
            matches = [p.name for p in snapshots
                       if (p / name).is_file() and (p / name).read_bytes() == source]
            if not matches:
                raise ValueError(f"{path} differs from every published base snapshot")
            copies[str(path)] = matches
            status = "" if matches[-1] == snapshots[-1].name else " (refresh requested)"
            print(f"{path} matches {','.join(matches)}{status}", flush=True)
    return copies


def freeze(work, base):
    """Keep the original group-to-base relative paths throughout the full run."""
    # sites runs the repository gate from the fifth parent of its
    # directory. Give it the real package and entry point. Node resolves
    # the entry point before selecting the working tree for its checks.
    repo = base.parents[2]
    if (ROOT / "sites/check.sh").is_file():
        for path in ["package.json", "scripts/check.mjs"]:
            if not (repo / path).is_file():
                raise ValueError(f"missing repository gate {repo / path}")
            (work / path).parent.mkdir(exist_ok=True)
            (work / path).symlink_to(repo / path)
    replica = work / "examples/exact3/engine/core-plan"
    shutil.copytree(ROOT, replica, ignore=shutil.ignore_patterns("__pycache__", "target", ".git"))
    frozen = work / "examples/exact3/base"
    shutil.copytree(base / "snapshot", frozen / "snapshot")
    shutil.copyfile(base / "refresh.py", frozen / "refresh.py")
    os.environ["CP_BASE_DIR"] = str(frozen)
    os.environ["PAINT_SNAPSHOTS"] = str(frozen / "snapshot")
    return replica


def sources(group):
    root = Path(group)
    manifest = root / "join.txt"
    if manifest.exists():
        for line in manifest.read_text().splitlines():
            rel = line.partition("#")[0].strip()
            if rel:
                path = root / rel
                if not path.resolve().is_relative_to(root.resolve()) or path.suffix != ".lsrk":
                    raise ValueError(f"{manifest}: invalid source {rel}")
                yield path
    else:
        for path in sorted(root.rglob("*.lsrk")):
            if set(path.parts) & {"oracle", "vendor", "tests", "target"}:
                continue
            if re.search(r"(^test_|_tests?$|^tests?$|^mutations$)", path.stem):
                continue
            yield path


def provider(path, names):
    """Use whole declarations from the pinned vendor, including private helpers."""
    source = Path("vendor", path + ".lsrk")
    blocks = re.split(r"(?=^(?:pub )?(?:const|record|fn) )", source.read_text(), flags=re.M)
    selected = []
    for name in names.split():
        block, = [b for b in blocks if re.match(r"(?:pub )?(?:const|record|fn) " + name + r"\b", b)]
        selected.append(block.replace("@export_abi\n", ""))
    return str(source), "\n".join(selected)


def schema_projection(path, text):
    """Elide only whole, identical declarations shared by standalone projections."""
    for name in ("SC_NONE", "sc_flag"):
        expected = provider("kernel/schema/common", name)[1].rstrip()
        pattern = rf"^(?:pub )?(?:const|fn) {name}\b[^\n]*(?:\n[ \t]+[^\n]*)*"
        matches = list(re.finditer(pattern, text, re.M))
        if not matches:
            continue
        if len(matches) != 1 or matches[0][0] != expected:
            raise ValueError(f"{path}: schema disagrees on {name}")
        text = text[:matches[0].start()] + text[matches[0].end():]
    return text


def evaluator_projection(text, native):
    """Keep the native group's public libm declarations when they agree."""
    pattern = r"^(?:pub )?(?:fn|record|const) ((?:base_|BaseMath|BASE_M_)\w+)[^\n]*(?:\n+[\t ]+[^\n]*)*"
    supplied = {m[1]: m[0].removeprefix("pub ")
                for m in re.finditer(pattern, native.read_text(), re.M)}

    def shared(match):
        if match[1] not in supplied:
            return match[0]
        if match[0].removeprefix("pub ") != supplied[match[1]]:
            raise ValueError(f"{native}: different evaluator dependency {match[1]}")
        return ""

    return re.sub(pattern, shared, text, flags=re.M)


def zero_membership(source):
    """Adapt the old zero set to the row map's explicit presence flag."""
    write = "cp_rows_change(edit root: current, edit store:, edit nodes:, cell: 0, key:, value:)"
    read = "return cp_rows_position(tree: current.tree, nodes:, cell: 0, key:)"
    if write not in source and read not in source:
        return source
    if source.count(write) != 1 or source.count(read) != 1:
        raise ValueError("unexpected zero set interface")
    return source.replace(write, write[:-1] + ", present: value!=0)").replace(
        read, "let found=" + read.removeprefix("return ") + "\n\t\treturn as_u64(found.present)")


def zero_suite():
    """Exercise the joined row signatures with the window writer's stock cases."""
    text = Path("vendor/base/text.lsrk").read_text()
    rows = Path("windows/oracle/zero.txt").read_text().splitlines()
    data = "".join("\\x%02x" % v for row in rows for v in json.loads(row))
    fragments = [text[text.index("pub fn base_scalar("):text.index("// Case data")],
                 Path("rows/vendor/read.lsrk").read_text(),
                 Path("rows/vendor/core/ordered.lsrk").read_text(),
                 next(line for line in Path("rows/runs.lsrk").read_text().splitlines()
                      if line.startswith("const CP_ROWS_NONE:")),
                 Path("rows/index.lsrk").read_text(), Path("rows/readers.lsrk").read_text(),
                 zero_membership(Path("windows/zeroes.lsrk").read_text()),
                 Path("windows/oracle/zero.lsrk").read_text(),
                 f'pub fn test_cp_windows_zero() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_windows_zero_vectors(data: b"{data}")\n']
    return "\n".join(fragments), len(rows)


def joined(landed):
    # The index join supplies types once plus the base UTF-8 functions.
    fragments = [("index", join())]
    if "session" in landed or "bytecode" in landed:
        sys.path.insert(0, str(Path.cwd()))
        from session.oracle.source import evaluator
        evaluation = evaluator()
        if "native" in landed:
            evaluation = evaluator_projection(evaluation, Path("native/vendor/native0.lsrk"))
        fragments.append(("vendor/engine/core-eval", evaluation))
    if "session" in landed:
        from session.oracle.source import region_declarations, data_declarations, frame_declarations, location_declarations
        fragments.extend(region_declarations())
        fragments.extend(data_declarations())
        from session.oracle.source import fault_declarations
        fragments.extend(fault_declarations())
        from session.oracle.source import value_declarations, shared_declarations
        fragments.extend(shared_declarations())
        fragments.extend(value_declarations())
        fragments.extend(frame_declarations())
        fragments.extend(location_declarations())
        fragments.append(provider("base/order", "base_less32 base_sift32 base_sort32 base_less64 base_sift64 base_sort64"))
    if "clocks" in landed:
        for rel in ("base/libm/integral", "base/libm/remainder",
                    "num/records", "num/writer", "num/date"):
            path = Path("vendor", rel + ".lsrk")
            fragments.append((str(path), path.read_text()))
    imports = []

    def inline(path, text):
        # K admits either indentation convention per file. A generated
        # unit must use the same one as the leading index declarations.
        if not re.search(r"^\t", text, re.M):
            text = re.sub(r"^(?:  )+", lambda m: "\t" * (len(m[0]) // 2), text, flags=re.M)
        lines = []
        for line in text.splitlines():
            match = re.fullmatch(r'from "[^"]+" import ([\w, ]+)', line)
            if match:
                imports.extend((path, n.strip()) for n in match[1].split(","))
            else:
                lines.append(line)
        return "\n".join(lines) + "\n"

    # Both links and lists call the same decimal reader. Select the
    # published files once, regardless of which group lands first.
    decimal = ("fields.lsrk", "number.lsrk")
    if {"links", "lists"}.intersection(landed):
        for name in decimal:
            source = Path("vendor/base", name)
            fragments.append((str(source), inline(source, source.read_text())))
    if {"sites", "native"}.intersection(landed):
        fragments.append(provider("kernel/schema/common", "SC_NONE sc_flag"))
    if "session" in landed:
        path, hinge = provider("route/geometry", "route_hinge")
        fragments.append((path, inline(path, hinge)))
        fragments.append(provider("base/text", "BASE_PAIRS BASE_CONTEXT base_word24 base_row "
                                  "base_kind base_follow base_emit base_case"))
    if {"native", "links", "display", "session"}.intersection(landed):
        fragments.append(provider("base/text", "BASE_PAGES BASE_FLAGS base_flags base_whitespace"))
    owners = [("index/owner.lsrk", "CpSizeIndex", Path("index/owner.lsrk").read_text())]
    for group in landed:
        if group == "index":
            continue
        for path in sources(group):
            if (group in ("links", "lists") and path.parts[1:3] == ("vendor", "base")
                    and path.name in decimal):
                # group_base already checked the standalone snapshot.
                continue
            text = path.read_text()
            if path == Path("windows/zeroes.lsrk"):
                text = zero_membership(text)
            if path.name == "types.lsrk" and text == Path("types.lsrk").read_text():
                continue
            if group in {"sites", "native"} and path.parts[1] == "vendor":
                text = schema_projection(path, text)
            if "session" in landed and path == Path("bytecode/vendor/selected.lsrk"):
                # The frame and page readers supply the original declaration.
                code = provider("plan/types", "PlanCode")[1].rstrip()
                if text.count(code) != 1:
                    raise ValueError(f"{path}: different PlanCode projection")
                text = text.replace(code, "")
            text = inline(path, text)
            owner = re.findall(r"^owner (\w+):", text, re.M)
            if owner:
                if len(owner) != 1:
                    raise ValueError(f"{path}: provide each owner in its own file")
                head, body = text.split("owner " + owner[0] + ":", 1)
                owners.append((str(path), owner[0], "owner " + owner[0] + ":" + body))
                text = head
            fragments.append((str(path), text))
    body, spans = "", []
    symbols = {}
    core = {}
    pattern = r"^(?:pub )?(?:fn|record|const) ((?:CORE_|Core|core_)\w+)[^\n]*(?:\n+[\t ]+[^\n]*)*"
    for name, text in fragments:
        # Standalone providers import overlapping projections of core.
        # Compare whole bodies before using a single definition.
        if (name.startswith(("vendor/engine/core/", "styles/vendor/core/", "admission/vendor/core/"))
                or name == "admission/status.lsrk"):
            def unique(match):
                symbol = match[1]
                declaration = match[0]
                if symbol not in core:
                    core[symbol] = declaration
                    return declaration
                if declaration != core[symbol]:
                    raise ValueError(f"{name}: different core declaration {symbol}")
                return ""

            text = re.sub(pattern, unique, text, flags=re.M)
        # Duplicate constants can silently mask a different dependency snapshot.
        for symbol in re.findall(r"^(?:pub )?(?:fn|record|sum|const) (\w+)", text, re.M):
            if symbol in symbols:
                raise ValueError(f"{symbol} defined in both {symbols[symbol]} and {name}")
            symbols[symbol] = name
        start = body.count("\n") + 1
        body += text + "\n"
        spans.append([name, start, body.count("\n")])
    for path, name in imports:
        if name not in symbols:
            raise ValueError(f"{path}: imported symbol {name} has no joined definition")
    return body, owners, spans


def is_mutation(row):
    # A generated input corpus can also have a random seed. Its test
    # count belongs with differential replay, never with source faults.
    return any(k in row for k in ("mutation", "seeded", "refused", "mutation_refused"))


def mutation_totals(faults):
    """Some groups emit one record per sample, others one per mutant."""
    tried = refused = 0
    batches = []
    for row in faults:
        count = row.get("tried", row.get("seeded", 1))
        result = row.get("refused_count", row.get("mutation_refused", row.get("refused", False)))
        if isinstance(result, dict) and "seeded" in row:
            # One failing replay is recorded for each replaced entry.
            result = len(result)
        if isinstance(result, list) and "skipped" in row:
            # Sites deliberately skips the whole public surface at once.
            count, result = row["skipped"], len(set(result))
        if type(count) is not int or count < 0 or not isinstance(result, int) or not 0 <= result <= count:
            raise ValueError("invalid mutation totals")
        if count != 1 or "tried" in row or "seeded" in row:
            if type(result) is not int:
                raise ValueError("expected mutation refusal count")
            batch = {k: row[k] for k in ("mutation", "file", "equivalent", "survivors", "all_survivors_explained") if k in row}
            batches.append(dict(batch, tried=count, refused=result))
        tried += count
        refused += int(result)
    totals = dict(mutations=tried, refused=refused)
    if batches:
        totals["mutation_batches"] = batches
    return totals


def release_group_builds(work, target):
    """Dispose of Rust profiles built exclusively for a finished group."""
    if (work.parent != TARGET or not work.name.startswith("cp_combined_")
            or target.parent != work / "cargo" or target.resolve() != target):
        raise ValueError("unexpected combined scratch directory")
    for parent, directories, _ in os.walk(target):
        for name in ("debug", "release"):
            if name not in directories:
                continue
            profile = Path(parent) / name
            if (not profile.is_symlink() and (profile / ".cargo-lock").is_file()
                    and (profile / "build").is_dir()):
                directories.remove(name)
                shutil.rmtree(profile)


def execute(log, label, command, cwd, **details):
    env = dict(os.environ, CARGO_NET_OFFLINE="true", PYTHONDONTWRITEBYTECODE="1")
    if label.endswith("/check.sh"):
        env["LASER_CACHE_DIR"] = str(Path(env["LASER_CACHE_DIR"]) / "cp_groups" / cwd.name)
    proof = cwd / "evidence.json"
    logfile = Path(env["TMPDIR"]) / (label.replace("/", "_") + ".log")
    group = label == "index" or label.endswith("/check.sh")
    if group:
        # Only the disposable replica may lose its previous evidence.
        assert cwd.is_relative_to(Path(env["TMPDIR"]) / "examples/exact3/engine/core-plan")
        # Groups patch different workspaces with the same package names.
        # A target from another copy can select a stale build script or
        # replace an rlib while rustdoc is still reading its dependencies.
        target = Path(env["TMPDIR"]) / "cargo" / label.split("/")[0]
        target.mkdir(parents=True, exist_ok=True)
        env["CARGO_TARGET_DIR"] = str(target)
        proof.unlink(missing_ok=True)
        print("Running", label, flush=True)
    parity = command[:2] == [LASER, "test"]
    if parity:
        command = parity_report.command(LASER, command[2])
    with logfile.open("wb") as stream:
        proc = subprocess.run(command, cwd=cwd, env=env, stdout=stream, stderr=subprocess.STDOUT)
    output = logfile.read_text(errors="replace")
    desc = shlex.join([str(arg) for arg in command]).replace(LASER, "$LASER")
    item = dict(step=label, command=desc.replace(sys.executable, "python3"), exit=proc.returncode, **details)
    if group:
        # Never parse the first test count from the combined stdout.
        # It omits other suites and can be an intentionally failed mutant.
        log.append(item)
        try:
            data = json.loads(proof.read_text())
            rungs = data.get("rungs") if isinstance(data, dict) else None
            if not isinstance(rungs, dict) or not any(rungs.get(k) for k in ("1", "2", "3")) or not all(
                isinstance(rungs.get(k, []), list) and all(isinstance(t, dict) for t in rungs.get(k, []))
                for k in ("1", "2", "3")
            ):
                raise ValueError("invalid rung data")
        except (OSError, ValueError) as err:
            item.update(exit=proc.returncode or 1, failure=f"no usable fresh evidence ({type(err).__name__})")
        else:
            cases = rungs.get("2", [])
            faults = [t for t in cases if is_mutation(t)]
            positive = [t for t in cases if not is_mutation(t)]
            if "vectors" in data:
                item["vectors"] = data["vectors"]
            item.update(
                verified=[t for t in rungs.get("1", []) if "lean_approved" in t or "approved" in t],
                replays=[t for t in positive if any(k in t for k in ("passed", "vectors", "seed", "refused_entries", "compared", "iterations_per_key_reader", "mismatches"))],
                integration=rungs.get("3", []),
            )
            try:
                item.update(mutation_totals(faults))
            except ValueError as err:
                item.update(exit=proc.returncode or 1, failure=str(err))
            if "failure" in data:
                item["failure"] = str(data["failure"]).replace(os.environ["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR").replace(str(TARGET), "$CARGO_TARGET_DIR")[:240]
        if proc.returncode:
            item["diagnostics"] = [line.strip() for line in output.splitlines()
                                   if re.search(r"\[LSR\d+\]|^error\[|^error:|^RuntimeError: \$LASER", line)][:12]
        print(label, item["exit"], item.get("failure", ""), flush=True)
        for row in item.get("integration", []):
            print({k: v for k, v in row.items() if k != "steps"}, flush=True)
        if proc.returncode and not item.get("integration"):
            print(output[-1800:], flush=True)
        else:
            # No later check uses this target. Retain the logs, ABI,
            # overlays and evidence, including any red package results.
            release_group_builds(Path(env["TMPDIR"]), target)
        return
    match = re.search(r"(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)", output)
    if match:
        good, total = [int(x) for x in match.groups() if x]
        item.update(lean_approved=good, lean_residual=total-good)
    result = re.search(r"(\d+)/(\d+) passed", output)
    if parity:
        passed, total = parity_report.counts(output, proc.returncode, cwd, command[2])
        item.update(passed=passed, tests=total, test_report_version=2)
    elif result:
        item.update(passed=int(result[1]), tests=int(result[2]))
    if proc.returncode:
        print(output[:1900], output[-1000:] if len(output) > 1900 else "", flush=True)
    log.append(item)
    print(label, proc.returncode, flush=True)


def build(records, work, landed):
    probe = work / "schema"
    counts = schema_files(probe)
    execute(records, "types", [LASER, "build", "client.lsrk", "--release", "--lean",
            "--emit-abi", "abi", "--static-lib", "abi/libschema.a"], probe, **counts)
    execute(records, "imports", [LASER, "test", "client.lsrk"], probe, **counts)
    execute(records, "types_wasm", [LASER, "build", "client.lsrk", "--release", "--lean",
            "--target=wasm32", "-o", "schema.wasm"], probe, **counts)
    shutil.copyfile("oracle/wasm.js", probe / "wasm.js")
    execute(records, "imports_wasm", ["node", "wasm.js", "schema.wasm", "test_cp_imports"], probe, **counts)
    loan_files(probe)
    execute(records, "loans", [LASER, "test", "loan.lsrk"], probe)
    execute(records, "loans_wasm", [LASER, "build", "loan.lsrk", "--release", "--lean",
            "--target=wasm32", "-o", "loan.wasm"], probe)
    execute(records, "loans_node", ["node", "wasm.js", "loan.wasm", "test_cp_loans"], probe)
    shared = work / "shared"
    shutil.copytree("shared", shared)
    shutil.copyfile("types.lsrk", shared / "types.lsrk")
    shutil.copyfile("links/links.lsrk", shared / "links.lsrk")
    shutil.copyfile("admission/links.lsrk", shared / "product_mask.lsrk")
    shutil.copyfile("session/clock.lsrk", shared / "clock.lsrk")
    shutil.copyfile("vendor/base/text.lsrk", shared / "text.lsrk")
    for name in ("records.lsrk", "rows.lsrk", "tables.lsrk", "values.lsrk", "plan.lsrk", "builder.lsrk"):
        shutil.copyfile(Path("vendor/plan/shared", name), shared / name)
    for name in ("eval_types.lsrk", "eval.lsrk", "redirect.lsrk"):
        shutil.copyfile(Path("vendor/engine/core-eval/shared", name), shared / name)
    shutil.copyfile("vendor/base/order.lsrk", shared / "order.lsrk")
    for path in sorted(shared.glob("*_tests.lsrk")):
        name = path.stem
        total = len(re.findall(r"^pub fn test_", path.read_text(), re.M))
        execute(records, name, [LASER, "test", path.name], shared)
        if not total or records[-1].get("passed") != total:
            records[-1].update(exit=1, failure="incomplete shared native tests")
        execute(records, name + "_wasm", [LASER, "build", path.name, "--release", "--lean",
                "--target=wasm32", "-o", name + ".wasm"], shared)
        execute(records, name + "_node", ["node", str(probe / "wasm.js"), name + ".wasm",
                "--suite", path.name, str(total)], shared)
        contract = name.removesuffix("_tests") + "_contract.js"
        if (shared / contract).exists():
            execute(records, name + "_contract", ["node", contract, name + ".wasm"], shared)
    if {"windows", "rows"} <= set(landed):
        code, cases = zero_suite()
        (work / "zero.lsrk").write_text(code)
        total = len(re.findall(r"^pub fn test_", code, re.M))
        execute(records, "zero", [LASER, "test", "zero.lsrk"], work, observations=cases)
        if not total or records[-1].get("passed") != total:
            records[-1].update(exit=1, failure="incomplete window membership checks")
        execute(records, "zero_wasm", [LASER, "build", "zero.lsrk", "--release", "--lean",
                "--target=wasm32", "-o", "zero.wasm"], work)
        execute(records, "zero_node", ["node", str(probe / "wasm.js"), "zero.wasm",
                "--suite", "zero.lsrk", str(total)], work, observations=cases)
    body, owners, spans = joined(landed)
    shutil.copyfile("types.lsrk", work / "types.lsrk")
    helpers = imported_owner(body)
    (work / "joined.lsrk").write_text(body)
    (work / "sources.json").write_text(json.dumps(spans, indent=2))
    execute(records, "joined", [LASER, "verify", "joined.lsrk", "--lean"], work,
            groups=landed, sha256=hashlib.sha256(body.encode()).hexdigest())
    execute(records, "library", [LASER, "build", "joined.lsrk", "--release", "--lean",
            "--emit-abi", "lib", "--static-lib", "lib/libplan.a"], work)
    # Compile the actual static-site provider separately. Its public gen
    # arguments are accepted by the standalone Rust 2021 adapter.
    import regions
    (work / "regions.lsrk").write_text(regions.source())
    execute(records, "regions", [LASER, "build", "regions.lsrk", "--release", "--lean",
            "--symbol-prefix", "cpr_", "--emit-abi", "regions_abi", "--static-lib",
            "regions_abi/libregions.a"], work)
    for i, (path, name, text) in enumerate(owners):
        src, abi = f"joined_{i}.lsrk", f"abi_{i}"
        (work / src).write_text(helpers + "\n" + text)
        execute(records, name, [LASER, "build", src, "--release", "--lean",
                "--owner", name, "--symbol-prefix", f"cp_{name}_", "--emit-abi", abi, "--static-lib", f"{abi}/lib{name}.a"],
                work, source=path, imported_records=helpers.count('from "types.lsrk" import '))
    # Force every object into a single link. Archive builds alone cannot
    # detect duplicate symbols between two standalone native owners.
    if all(r["exit"] == 0 for r in records if "source" in r or r["step"] in ("library", "regions")):
        (work / "link.c").write_text("int main(void) { return 0; }\n")
        libs = ["lib/libplan.a", "regions_abi/libregions.a"] + [f"abi_{i}/lib{name}.a" for i, (_, name, _) in enumerate(owners)]
        if sys.platform == "darwin":
            link = ["-Wl,-all_load", *libs]
        else:
            link = ["-Wl,--whole-archive", *libs, "-Wl,--no-whole-archive"]
        execute(records, "link", [os.environ.get("CC", "cc"), "-ffp-contract=off", "link.c",
                *link, "-lm", "-o", "linked"], work)


def main():
    base = Path(os.environ.get("CP_BASE_DIR", "../../base")).resolve()
    landed = groups()
    copies = group_base(landed, base)
    args = sys.argv[1:]
    if args == ["replay"]:
        index = subprocess.call([sys.executable, "-B", "oracle/check.py", *args])
        session = subprocess.call([sys.executable, "-B", "oracle/check.py", *args], cwd="session")
        return index or session
    if args in (["bench"], ["differential"]):
        return subprocess.call([sys.executable, "-B", "oracle/check.py", *args])
    if args not in ([], ["joined"]):
        sys.exit("usage: ./check.sh [joined|differential|bench|replay]")
    work = Path(tempfile.mkdtemp(dir=TARGET, prefix="cp_combined_"))
    os.environ["TMPDIR"] = str(work)
    print("Combined logs", work, flush=True)
    report = pins(Path(os.environ["RUST_TREE"]), LASER)
    report.update(landed=landed, group_base=copies, schema_sha256=hashlib.sha256(Path("types.lsrk").read_bytes()).hexdigest())
    checks = report["checks"] = []
    try:
        if not args:
            # Freeze every group's sources together. Later merges must not
            # change the join after the first group's replay has started.
            replica = freeze(work, base)
            os.chdir(replica)
            for group in landed:
                if group == "index":
                    execute(checks, "index", [sys.executable, "-B", "oracle/check.py"], replica)
                    if not (replica / group / "check.sh").is_file():
                        continue
                if (replica / group / "check.sh").is_file():
                    execute(checks, group + "/check.sh", ["bash", "./check.sh"], replica / group)
                elif list(sources(group)):
                    checks.append(dict(step=group + "/check.sh", exit=1, failure="missing group check.sh"))
                else:
                    checks.append(dict(step=group, exit=0, interface_only=True))
        build(checks, work, landed)
    except Exception as exc:
        report["failure"] = str(exc).replace(str(work), "$BUILD")
        raise
    finally:
        os.chdir(ROOT)
        output = "joined-evidence.json" if args else "combined-evidence.json"
        Path(output).write_text(evidence_text(report, work))
        if not args and checks:
            # Preserve the original index evidence and its failures. Include
            # the session replay and joined checks in the crate-level proof.
            top = Path("evidence.json")
            if "integration" in checks[0]:
                index = json.loads((replica / "evidence.json").read_text())
            else:
                index = {k: v for k, v in report.items() if k != "checks"}
                index.update(rungs={}, failure=checks[0]["failure"])
            index["combined"] = report
            top.write_text(evidence_text(index, work))
        if "failure" in report or any(r["exit"] for r in checks):
            print("Logs and joined sources retained at", work)
        else:
            shutil.rmtree(work)
    return int(any(r["exit"] for r in checks))


if __name__ == "__main__":
    sys.exit(main())
