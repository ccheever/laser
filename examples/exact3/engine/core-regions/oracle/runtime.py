"""Observe completed calls across the generated ABI in the disposable test build."""
import os
from pathlib import Path
import re
import subprocess


TRACE = r"""
    // Record each calling thread without a Rust allocation on its path,
    // so allocation-counting tests observe only the adapter. The file is
    // written once, when the process exits.
    {
        unsafe extern "C" {
            fn getenv(name: *const std::ffi::c_char) -> *const std::ffi::c_char;
            fn atexit(f: extern "C" fn()) -> std::ffi::c_int;
        }
        const SLOTS: usize = 4096;
        static THREADS: [std::sync::OnceLock<std::thread::Thread>; SLOTS] =
            [const { std::sync::OnceLock::new() }; SLOTS];
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        static REGISTER: std::sync::Once = std::sync::Once::new();
        extern "C" fn dump() {
            use std::io::Write;
            let used = NEXT.load(std::sync::atomic::Ordering::SeqCst);
            assert!(used <= SLOTS, "more than {SLOTS} threads called NAME");
            let root = std::path::PathBuf::from(std::env::var_os("REGIONS_HITS").unwrap());
            let mut file = std::fs::OpenOptions::new().create(true).append(true)
                .open(root.join("NAME")).unwrap();
            let exe = std::env::current_exe().unwrap();
            let cwd = std::env::current_dir().unwrap();
            for slot in &THREADS[..used] {
                let thread = slot.get().unwrap();
                let row = format!("{}\t{}\t{}\n", exe.display(), cwd.display(), thread.name().unwrap_or(""));
                file.write_all(row.as_bytes()).unwrap();
            }
        }
        std::thread_local! {
            static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }
        if !SEEN.replace(true) {
            REGISTER.call_once(|| {
                assert!(!unsafe { getenv(c"REGIONS_HITS".as_ptr()) }.is_null());
                assert_eq!(unsafe { atexit(dump) }, 0);
            });
            let at = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if at < SLOTS {
                THREADS[at].set(std::thread::current()).unwrap();
            }
        }
    }
"""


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
        # Neither the skip test nor the trace may allocate through Rust:
        # unchanged tests count allocations on their own thread.
        bypass = """
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| {
        unsafe extern "C" {
            fn getenv(name: *const std::ffi::c_char) -> *const std::ffi::c_char;
        }
        let value = unsafe { getenv(c"REGIONS_SKIP".as_ptr()) };
        !value.is_null() && unsafe { std::ffi::CStr::from_ptr(value) }.to_bytes() == b"NAME"
    }) {
        static FLAG: std::sync::Once = std::sync::Once::new();
        FLAG.call_once(|| std::fs::write(std::env::var_os("REGIONS_BYPASS").unwrap(), "NAME").unwrap());
        if std::env::var_os("REGIONS_SILENT_DEFAULT").is_some() {
            return Ok(Default::default());
        }
        return Err(LaserError::ContractViolation);
    }
""".replace("NAME", name)
        return signature + bypass + body + "\n" + TRACE.replace("NAME", name).rstrip("\n")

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
                # A completed call alone does not demonstrate that an unchanged
                # caller depends on the answer. Keep all independent audit caps.
                if name in report["rung3"]["suite_defaults_rejected"] and name not in CAPS:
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

CAPS = {"cr_binding", "cr_fill", "cr_cut", "cr_held", "cr_literal_argument",
        "cr_outside", "cr_locate", "cr_publish"}
# Keep the previous assertion challenges even for exports that also
# have a witness in an unchanged test.
DIRECT = {"cr_binding", "cr_cut", "cr_fill", "cr_schedule", "cr_cached",
          "cr_freeze", "cr_publish", "cr_stage", "cr_locate", "cr_debit",
          "cr_gate_walk", "cr_walk", "cr_outside"}


def challenge(section, ws, work):
    """Require an early refusal per binding. Give rung 3 only for a silent kill."""
    stages = section["completed_calls"]
    root = ws.parent / "hits"
    log = work / "skip"
    log.mkdir(exist_ok=True)
    controls = set()
    early, assertions, witnesses, attempts = {}, {}, {}, {}
    def callers(stage, name):
        if name not in stages[stage]:
            return []
        rows = [line.split("\t") for line in (root/stage/name).read_text().splitlines()]
        if stage == "app-modules":
            exe, cwd, _ = rows[0]
            return [(stage,exe,cwd,"main")]
        # Main/build script invocations are not test cases. Only replay
        # tests actually listed as passing by the corresponding cargo test.
        suite = (work/(stage+".log")).read_text()
        unique = {(stage,exe,cwd,test) for exe,cwd,test in rows
                  if test and test!="main" and "test "+test+" ... ok" in suite}
        return sorted(unique,key=lambda x: ("each_length" in x[3], x[3]))

    def run(caller, name, mode, seq=0):
        stage,exe,cwd,test=caller
        app=stage=="app-modules"
        command=[exe] if app else [exe,"--exact",test]
        directory=root/f"{mode}-{name}-{seq}"
        directory.mkdir()
        flag=directory/"bypass"
        env=dict(os.environ, REGIONS_HITS=str(directory))
        for key in ("REGIONS_SKIP","REGIONS_BYPASS","REGIONS_SILENT_DEFAULT"):
            env.pop(key,None)
        # Run each selected test unfaulted in the identical working
        # directory. Never attribute a fixture or launch error to a skip.
        if caller not in controls:
            base=subprocess.run(command,cwd=cwd,env=env,capture_output=True,timeout=600)
            assert base.returncode==0 and (app or b"1 passed;" in base.stdout), (caller,base.stderr[-500:])
            if app:
                assert base.stdout==(work/"vectors.lsrk").read_bytes()
            controls.add(caller)
            (directory/name).unlink()
        env.update(REGIONS_SKIP=name,REGIONS_BYPASS=str(flag))
        if mode!="error":
            env["REGIONS_SILENT_DEFAULT"]="1"
        result=subprocess.run(command,cwd=cwd,env=env,capture_output=True,timeout=600)
        (log/directory.name).write_bytes(result.stdout+result.stderr)
        assert flag.read_text()==name and not (directory/name).exists(), (caller,name,mode)
        return result

    for name in sorted(set().union(*stages.values())):
        app=callers("app-modules",name)
        suites=[callers(stage,name) for stage in ("exact-core-regions","exact-core-products","exact-core-plan")]
        choices=app+[c for group in suites for c in group]
        assert choices, ("no reproducible caller",name)
        stage,_,_,test=choices[0]
        result=run(choices[0],name,"error")
        assert result.returncode!=0, ("bypass survived", name, stage, test)
        early[name]=[stage,test,result.returncode]
        if name in DIRECT:
            wrong=run(app[0],name,"default")
            assert wrong.returncode!=0 and b"assertion" in wrong.stderr, (name,wrong.stderr[-500:])
            assertions[name]=wrong.returncode
        # Try bounded numbers of small, independent tests. A miss costs
        # a rung. Never substitute a successful vector run as suite proof.
        if any(suites):
            history=attempts[name]=[]
            for group in suites:
                for caller in group[:1 if name in CAPS else 5]:
                    stage,_,_,test=caller
                    result=run(caller,name,"suite",len(history))
                    record=[stage,test,result.returncode]
                    history.append(record)
                    if result.returncode==101 and b"1 failed;" in result.stdout:
                        witnesses[name]=record
                        break
                if name in witnesses:
                    break
        print("challenged",name,"suite" if name in witnesses else "no suite witness",flush=True)
    assert set(early)==set().union(*stages.values())
    assert set(assertions)==DIRECT
    section.update(early_returns_rejected=early,silent_defaults_rejected=assertions,
                   suite_default_attempts=attempts,suite_defaults_rejected=witnesses,
                   independent_caps=sorted(CAPS),unfaulted_controls=len(controls))
