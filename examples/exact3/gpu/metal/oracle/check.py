"""Build K without Rust, refresh private Rust observations, then compare both."""
import csv
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import shutil
import subprocess
import sys

S = Path(os.environ["GM_WORK"])
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
if mode not in ("check", "verify-seeds", "seed", "record", "replay", "bench", "build", "smoke", "integrate", "harvest"):
    sys.exit("expected check, record, replay, bench or build")
commands = []
mac = platform.system() == "Darwin"


def run(args, log, *, expected_failure=False, **kwargs):
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kwargs)
    (S / log).write_text(p.stdout)
    cmd = " ".join(map(str, args)).replace(str(S), "$GM_WORK").replace(laser, "$LASER")
    if "cwd" in kwargs:
        cmd = "cd " + str(kwargs["cwd"]).replace(str(S), "$GM_WORK") + " && " + cmd
    commands.append(dict(command=cmd, exit=p.returncode))
    if bool(p.returncode) != expected_failure:
        print(p.stdout[-4000:], file=sys.stderr)
        sys.exit(f"{cmd} returned {p.returncode}")
    return p.stdout


def workspace(name):
    # Cargo keys build scripts by package. Keep distinct overlays in
    # distinct targets so an older set of native link flags cannot leak.
    os.environ["CARGO_TARGET_DIR"] = str(S / ("target_" + name))
    tree = S / name
    src = Path(os.environ["RUST_TREE"]).resolve() / "gpu"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(src, tree, ignore=shutil.ignore_patterns("target", ".git"))
    return tree


def add_module(tree, name, path):
    src = tree / "metal/src"
    with (src / "lib.rs").open("a") as lib:
        lib.write(f"\n#[cfg(test)] mod {name};\n")
    shutil.copyfile(path, src / (name + ".rs"))


def cargo(tree, *args):
    return ["cargo", "test", "--offline", "--locked", "--manifest-path", tree / "Cargo.toml",
            "-p", "exact-gpu-metal", *args]


def seams(lines):
    table=csv.DictReader(Path("SEAMS.tsv").read_text().splitlines(),delimiter="\t")
    assert table.fieldnames==["seam","kind","rows waiting","lines waiting","state"]
    names=set()
    waiting=set()
    counts={"open":0,"published":0,"adopted":0}
    last=sum(lines.values())
    for row in table:
        name=row["seam"]
        assert name and name not in names,name
        names.add(name)
        assert row["kind"] in {"storage","payload","map","object","callback"}, name
        paths=row["rows waiting"].split(",")
        assert len(set(paths))==len(paths),name
        size=sum(lines[p] for p in paths)
        assert size==int(row["lines waiting"]) and 0<size<=last,name
        last=size
        waiting.update(paths)
        counts[row["state"]]+=1
    owners=list(csv.DictReader(Path("shared/arenas.tsv").read_text().splitlines(),delimiter="\t"))
    assert {o["seam"] for o in owners}<=names
    assert len({o["prefix"] for o in owners})==len(owners)
    return dict(states=counts,owners=len(names),typed_arenas=len(owners),
                files=len(waiting),physical_lines=sum(lines[p] for p in waiting))


def inventory():
    root = Path(os.environ["RUST_TREE"])
    rows = list(csv.DictReader(Path("GROUPS.tsv").read_text().splitlines(), delimiter="\t"))
    assigned = {}
    groups = set()
    for row in rows:
        if row["needs"] != "-":
            assert set(row["needs"].split(",")) <= groups
        owner = row["group"]
        assert owner not in groups
        groups.add(owner)
        for file in row["paths"].split(","):
            assert file not in assigned, file
            assigned[file] = owner
    found = {str(p.relative_to(root)) for p in (root/"gpu/metal").rglob("*.rs")}
    assert set(assigned) == found, set(assigned)^found
    lines = {f:len((root/f).read_bytes().splitlines()) for f in found}
    by_group = {}
    for group in rows:
        key = group["group"]
        base = Path(".") if key == "reports" else Path(key)
        table = base / "coverage.csv"
        entries = list(csv.DictReader(table.read_text().splitlines()))
        owned = group["paths"].split(",")
        assert sorted(r["rust_path"] for r in entries)==sorted(owned), table
        for row in entries:
            path = row["rust_path"]
            assert int(row["rust_lines"])==lines[path], path
            for file in row["k_paths"].split():
                assert (base / file).is_file(), file
        by_group[key] = dict(files=len(entries), physical_lines=sum(lines[p] for p in owned))
    return dict(seams=seams(lines),groups=len(groups), files=len(found), physical_lines=sum(lines.values()),
                lead_files=by_group["reports"]["files"], coverage=by_group)


def check_vendor():
    entries = list(csv.DictReader(Path("vendor-revisions.tsv").read_text().splitlines(), delimiter="\t"))
    snapshots = Path("../../base/snapshot")
    current = max((p.name for p in snapshots.glob("[0-9][0-9][0-9]")), default=None)
    for row in entries:
        relative = row["source"].removeprefix("gpu/").replace("base/snapshot/", "base/")
        data = Path("vendor", relative).read_bytes()
        digest = hashlib.sha1(f"blob {len(data)}\0".encode()+data).hexdigest()
        assert digest == row["git_blob"], relative
        provider = row["provider"]
        if provider.startswith("base/snapshot/"):
            version, tail = provider.split("/",3)[2:]
            if current is not None:
                matches = sorted(p.name for p in snapshots.iterdir()
                                 if (p/tail).is_file() and (p/tail).read_bytes()==data)
                print(relative, "matches base", matches, flush=True)
                assert matches and matches[-1]==current, relative
            else:
                print(relative, "base", version, "by pinned blob (isolated archive)")
    return len(entries)


def harvest():
    from sdk_traces import observe, check_adapter
    requests = observe(S, run)
    check_adapter(S, run)
    tree = workspace("oracle")
    if full:
        from cases import capture
        capture(S, tree, cargo, run, mixed=False)
    add_module(tree, "gm_oracle", "oracle/harvest.rs")
    add_module(tree, "gm_oracle_sampling", "oracle/sampling.rs")
    src = tree / "metal/src"
    (src / "gm_reference.rs").write_text((src / "timestamps.rs").read_text() + Path("oracle/observe.rs").read_text())
    add_module(tree, "gm_oracle_counter", "oracle/counter.rs")
    host = (src / "ffi/timestamps.rs").read_text()
    add_module(tree, "gm_oracle_probe", "oracle/probe.rs")
    lookup = host[host.index("pub(crate) fn timestamp_counter_set("):host.index("pub(crate) fn sample_timestamps(")]
    allocate = host[host.index("pub(crate) fn counter_sample_buffer("):host.index("pub(crate) fn attach_pass_timestamps(")]
    (src / "gm_probe_reference.rs").write_text("use super::*;\n" + lookup + allocate)
    begin = host.index("pub(crate) fn resolve_timestamps(")
    (src / "gm_resolve.rs").write_text("use super::*;\n"+host[begin:])
    from integration import link
    shutil.copyfile("oracle/adapter/timestamps.rs", src / "gm_candidate.rs")
    link(tree, ["joined"])
    add_module(tree, "gm_oracle_memory", "oracle/memory.rs")
    shutil.copyfile("oracle/feedback.rs", tree / "metal/src/gm_feedback.rs")
    with (tree / "metal/src/gm_oracle.rs").open("a") as f:
        f.write('\n#[path = "gm_feedback.rs"] mod observations;\n')
    # Add the workspace's existing libm resolution to the test dependencies only.
    manifest = tree / "metal/Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dev-dependencies]", '[dev-dependencies]\nlibm = "=0.2.16"'))
    lock = tree / "Cargo.lock"
    prefix, suffix = lock.read_text().split('name = "exact-gpu-metal"')
    lock.write_text(prefix + 'name = "exact-gpu-metal"' + suffix.replace(' "objc2",', ' "libm",\n "objc2",', 1))
    result = run(cargo(tree, "--lib", "gm_oracle", "--", "--nocapture"), "harvest.log")
    assert "test gm_oracle::ticks ... ok" in result
    for name in ["ticks.tsv", "duration.tsv", "feedback.tsv", "memory.tsv", "sampling.tsv", "reuse.tsv", "counter.tsv", "probe.tsv", "errors.tsv"]:
        if mode in ("record","harvest"):
            shutil.copyfile(S / name, Path("oracle", name))
        assert (S / name).read_bytes() == Path("oracle", name).read_bytes(), name
    return dict(sdk_traces=requests, tests=int(re.search(r"test result: ok. (\d+) passed", result)[1]),
                paged_passes=int(re.search(r"paged passes (\d+)", result)[1]),
                counter_inputs=int(re.search(r"counter inputs (\d+)", result)[1]),
                counter_valid=int(re.search(r"counter inputs \d+ valid (\d+)", result)[1]),
                platform_round_differences=int(re.search(r"platform round differences (\d+)",result)[1]))


def stage():
    files = Path("reports/join.txt").read_text().splitlines()
    for path in [Path("shared.lsrk"), Path("vendor/base/007/libm/integral.lsrk"),
                 *(Path("reports", file) for file in files)]:
        shutil.copyfile(path, S / path.name)
    return files


def build(files):
    result = {}
    for name in ("sampling","feedback","memory","counter","probe","requests"):
        assert name+".lsrk" in files
        text = run([laser, "build", S / (name+".lsrk"), "--release", "--lean", "--emit-abi", S / "abi",
                    "--static-lib", S / f"libgm_{name}.a"], name+"-lean.log")
        print(text.splitlines()[0], file=sys.stderr)
        approved, total = map(int, (re.search(r"LEAN (\d+)/(\d+)", text) or re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean", text)).groups())
        result[name] = dict(approved=approved, residual=total-approved)
    return result


def replay_source():
    from replay import generate
    return generate(S / "replay.lsrk", os.getenv("GM_FOCUS", "") if mode == "replay" else "")


def test(fault=False):
    output = run([laser, "test", S / "replay.lsrk", "--json"], "fault.log" if fault else "test.log",
                 expected_failure=fault)
    from test_report import completed
    report = json.loads(output)
    completed(report, S / "replay.lsrk", negative=fault)
    if fault:
        assert report["failed"] > 0
        return report["failed"]
    assert report["ok"] and report["passed"] > 0 and len(report["arms"]) == 3
    print("reports",report["passed"],report["arms"],file=sys.stderr)
    return dict(tests=report["passed"], arms=report["arms"])


def mutations():
    import seeded
    from replay import generate

    def prepare(name):
        stem = Path(name).stem
        entry = S / "replay.lsrk"
        generate(entry, stem)
        vectors = [Path("oracle", stem+".tsv")]
        if stem not in ("duration", "ticks"):
            vectors.append(Path("oracle", ("request" if stem == "requests" else stem)+"_replay.lsrk"))
        if stem in ("sampling", "probe"):
            vectors.append(Path("oracle", "reuse.tsv" if stem == "sampling" else "errors.tsv"))
        return entry, vectors

    edits = [
        ("requests", "packet[1]=0\n\tpacket[2]=0", "packet[1]=1\n\tpacket[2]=0"),
        ("requests", "packet[7]=samples", "packet[7]=0"),
        ("requests", "packet[9]=disabled", "packet[9]=end"),
        ("requests", "packet[13]=end", "packet[13]=start"),
        ("ticks", "now.cpu<=base.cpu", "now.cpu<base.cpu"),
        ("ticks", "end-start", "end-%start+%1"),
        ("ticks", "nanos>=18446744073709551616.0", "nanos>=9223372036854775808.0"),
        ("probe", "if observed: return 4", "if observed: return 2"),
        ("probe", "if output.len<n", "if output.len<=n"),
        ("probe", "prefix.len+i", "prefix.len+0"),
        ("counter", "count!=0", "count==0"),
        ("counter", "count<=available", "count<available"),
        ("counter", "count)*8", "count)*7"),
        ("counter", "read_u64_le(i*8)", "read_u64_le(0)"),
        ("sampling", "needed<cap*2", "needed<=cap*2"),
        ("sampling", "slot>=2048", "slot>2048"),
        ("sampling", "if n==3", "if n==2"),
        ("sampling", "reply[0]=as_u64(passes[slot+2])", "reply[0]=as_u64(passes[slot+1])"),
        ("memory", "if not present: return 5", "if not present: return 6"),
        ("sampling", "if not first_page or", "if first_page or"),
        ("sampling", "(words<<32)|1", "(words<<32)|0"),
        ("memory", "totals[2]+bytes", "totals[2]-%bytes"),
        ("memory", "if source==10: totals", "if source==11: totals"),
        ("duration", "remainder>half", "remainder>=half"),
        ("feedback", "row.answer!=3", "row.answer==3"),
        ("feedback", "row.committed=1", "row.committed=0"),
        ("feedback", "now-row.since<GM_WAIT", "now-row.since<=GM_WAIT"),
        ("feedback", "book[1]=book[1]+1", "book[1]=book[1]+0"),
        ("feedback", "if row.key==key and row.committed==0:\n\t\t\treturn gm_feedback_remove", "if false:\n\t\t\treturn gm_feedback_remove"),
    ]
    labelled = [(file+".lsrk", f"{file}: {old} -> {new}", old, new) for file, old, new in edits]
    return seeded.check("reports", S, labelled, prepare, test, mode == "seed")


files = stage()
if mode in ("verify-seeds", "seed"):
    mutations()
    sys.exit()
if mode == "replay":
    replay_source()
    test()
    if os.getenv("GM_FOCUS") == "requests":
        run([laser, "build", S / "requests.lsrk", "--release", "--lean", "--target=wasm32",
             "-o", S / "requests.wasm"], "requests-wasm-build.log")
        run(["node", "oracle/requests.mjs", S / "requests.wasm"], "requests-wasm.log")
    sys.exit()
vendors = check_vendor()
from join import joined, run_groups
full = mode in ("check","record")
lean = build(files)
landed = run_groups(S, run) if full else {}
combined = joined(S, run, full)
if mode in ("smoke", "integrate"):
    from integration import integrate
    print(integrate(workspace("integrated"), ["joined"], cargo, run, mode == "smoke"))
    sys.exit()
if mode == "bench":
    if mac:
        from bench import benchmark
        benchmark(S, workspace("bench"), cargo, run, add_module)
    else:
        print("not run (Apple-only Metal)")
    sys.exit()
if mode == "build":
    sys.exit()
oracle = harvest() if mac else "not run (Apple-only Metal)"
if mode == "harvest": sys.exit()
counts = replay_source()
replay = test()
refused = mutations()
integration = "not run (Apple-only Metal)"
if mac:
    from integration import integrate, bypass
    tree = workspace("integrated")
    integration = integrate(tree, ["joined"], cargo, run)
    from cases import capture, verify
    from sdk_traces import controls
    capture(S, tree, cargo, run, mixed=True)
    integration["unit_replay"] = verify(S, run)
    from test_inputs import exercise
    integration["group_cases"] = exercise(S,tree,cargo,run)
    integration["bypass_rejected"] = controls(tree, cargo, run) + bypass(tree, cargo, run)
    print({k:v for k,v in integration.items() if k!='group_cases'})
evidence = dict(inventory=inventory(), joined=combined, group_checks=landed, vendor_blobs=vendors, compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                rustc=run(["rustc", "--version"], "rustc.log").strip(),
                host=[platform.system(),platform.machine()], commands=commands, rung1=lean,
                rung2=dict(oracle=oracle, vectors=counts, **replay, refused=refused, seeded="verified"), rung3=integration)
Path("evidence.json").write_text(json.dumps(evidence,indent=2) + "\n")
