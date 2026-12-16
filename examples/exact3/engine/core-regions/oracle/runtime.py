"""Observe completed calls across the generated ABI in the disposable test build."""
import os
from pathlib import Path
import re
import subprocess


def instrument(abi):
    # Only the copy linked into the test adapter gets probes. The original
    # Rust tests, the generated native archive and release bench stay intact.
    source = (abi / "regions.rs").read_text()
    seen = set()

    def trace(match):
        prefix, name = match.groups()
        assert name not in seen
        seen.add(name)
        signature, body = prefix.split("\n", 1)
        bypass = """
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("REGIONS_SKIP").as_deref() == Ok("NAME")) {
        std::fs::write(std::env::var_os("REGIONS_BYPASS").unwrap(), "NAME").unwrap();
        if std::env::var_os("REGIONS_SILENT_DEFAULT").is_some() {
            return Ok(Default::default());
        }
        return Err(LaserError::ContractViolation);
    }
""".replace("NAME", name)
        return signature + bypass + body + """
    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {
        let root = std::path::PathBuf::from(std::env::var_os("REGIONS_HITS").unwrap());
        use std::io::Write;
        let mut file = match std::fs::File::create_new(root.join("NAME")) {
            Ok(f) => f,
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists => return,
            Err(e) => panic!("{e}"),
        };
        writeln!(file, "{}", std::env::current_exe().unwrap().display()).unwrap();
        writeln!(file, "{}", std::thread::current().name().unwrap_or("")).unwrap();
    });""".replace("NAME", name)

    code = re.sub(r"(?ms)^(pub fn (cr_\w+)\([^\n]*?\{\n(?:(?!^}).)*?LaserError::from_status\(st\)\?;)", trace, source)
    exports = set(re.findall(r"(?m)^pub fn (cr_\w+)\(", source))
    assert seen == exports and seen
    path = abi / "observed.rs"
    path.write_text(code)
    return path, exports


def begin(ws, stage):
    root = ws.parent / "hits" / stage
    root.mkdir(parents=True)
    os.environ["REGIONS_HITS"] = str(root)
    return root


def record(section, path):
    names = sorted(p.name for p in path.iterdir())
    assert names, f"{path.name} did not complete a K call"
    section.setdefault("completed_calls", {})[path.name] = names


def summarize(section, exports):
    seen = set().union(*section["completed_calls"].values())
    assert seen == exports, ("skipped K exports", sorted(exports - seen))
    section["observed_exports"] = len(seen)
    section["unobserved_exports"] = sorted(exports - seen)


def functions(report, work):
    """Give each implementation body the strongest direct evidence we have."""
    import csv
    from collections import Counter

    suites = report["rung3"]["completed_calls"]
    vectors = Path("oracle/vectors.lsrk").read_text()
    seeds = {}
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        file, case, before, _ = line.split("\t")
        source = Path(file).read_text()
        # reject_mutant already required a unique site and a failed case.
        name = re.findall(r"(?m)^(?:pub )?fn (cr_\w+)\(", source[:source.index(before.replace(r"\n", "\n").replace(r"\t", "\t"))])[-1]
        seeds.setdefault(name, set()).add(case)

    counts = Counter()
    with (work / "functions.csv").open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["file", "function", "rung", "completed_in", "rejected_by"])
        for file in Path("order").read_text().split():
            for name in re.findall(r"(?m)^(?:pub )?fn (cr_\w+)\(", Path(file).read_text()):
                stages = [stage for stage in suites if name in suites[stage]]
                cases = sorted(seeds.get(name, []))
                rung = 1
                if stages or any("pub fn test_cr_" + c + "(" in vectors for c in cases):
                    rung = 2
                # The second audit ran every unchanged caller with the
                # binding defaulted. These five had no observable effect.
                differential_only={"cr_binding","cr_fill","cr_cut","cr_held","cr_literal_argument"}
                if name not in differential_only and any(stage.startswith("exact-core-") for stage in stages):
                    rung = 3
                writer.writerow([file, name, rung, " ".join(stages), " ".join(cases)])
                counts[rung] += 1
    # A return from a different suite must not hide a missing adapter path.
    with open("functions.csv", newline="") as f:
        for r in csv.DictReader(f):
            for stage in r["completed_in"].split():
                assert r["function"] in suites[stage], ("missing call", stage, r["function"])
    report["function_rungs"] = dict(counts)


def coverage(report, rust):
    """Cross-check row counts and the named runtime claims against this run."""
    import csv
    calls = report["rung3"]["completed_calls"]
    reached = set().union(*(set(names) for stage, names in calls.items()
                            if stage.startswith("exact-core-")))
    files = {p.relative_to(rust).as_posix(): p.read_bytes().count(b"\n")
             for p in (rust / "engine/core-regions/src").rglob("*.rs")}
    with open("coverage.csv", newline="") as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == len(files)
    assert {r["rust_path"]: int(r["rust_lines"]) for r in rows} == files
    for row in rows:
        paths = row["k_paths"].split()
        assert set(paths) <= set(Path("order").read_text().split())
        if row["rung"] == "3":
            claims = set(re.findall(r"\bcr_\w+", row["notes"]))
            bodies = set().union(*(set(re.findall(r"(?m)^pub fn (cr_\w+)\(", Path(p).read_text()))
                                   for p in paths))
            assert claims and claims <= bodies & reached, (row, claims - (bodies & reached))
    report["rust_lines"] = files

def challenge(section, ws, work):
    """Run one real caller per export with the binding returning before K."""
    stages = section["completed_calls"]
    root = ws.parent / "hits"
    log = work / "skip"
    log.mkdir(exist_ok=True)
    rejected = {}
    for name in sorted(set().union(*stages.values())):
        stage = next(k for k in ("app-modules", "exact-core-regions", "exact-core-products",
                                  "exact-core-plan") if name in stages[k])
        exe, test = (root/stage/name).read_text().splitlines()
        path = root / ("without-" + name)
        path.mkdir()
        flag = path / "early-return"
        env = dict(os.environ, REGIONS_SKIP=name, REGIONS_HITS=str(path), REGIONS_BYPASS=str(flag))
        command = [exe]
        cwd = Path.cwd()
        if stage != "app-modules":
            cwd = ws / "engine" / stage.removeprefix("exact-")
            if test and test != "main":
                command += ["--exact", test]
        env.pop("REGIONS_SILENT_DEFAULT",None)
        result = subprocess.run(command, cwd=cwd, env=env, capture_output=True, timeout=180)
        (log/(name+".log")).write_bytes(result.stdout+result.stderr)
        assert flag.exists() and flag.read_text()==name, (stage, name, test, result.stderr[-400:])
        assert not (path/name).exists()
        assert result.returncode != 0, ("bypass survived", name, stage, test)
        rejected[name] = [stage, test, result.returncode]
        if name in {"cr_binding", "cr_cut", "cr_fill", "cr_schedule",
                    "cr_cached", "cr_freeze", "cr_publish", "cr_stage", "cr_locate",
                    "cr_debit", "cr_gate_walk", "cr_walk"}:
            assert stage=="app-modules"
            flag.unlink()
            env["REGIONS_SILENT_DEFAULT"]="1"
            wrong=subprocess.run(command,cwd=cwd,env=env,capture_output=True,timeout=180)
            (log/(name+".default.log")).write_bytes(wrong.stdout+wrong.stderr)
            assert flag.read_text()==name and not (path/name).exists()
            assert wrong.returncode!=0 and b"assertion" in wrong.stderr, (name,wrong.stderr[-500:])
            section.setdefault("silent_defaults_rejected",{})[name]=wrong.returncode
    section["early_returns_rejected"] = rejected
