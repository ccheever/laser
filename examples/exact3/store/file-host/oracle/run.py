"""Rebuild the unmodified store subset in scratch and replay private calls."""
import mutations
import bypass
import capture
import core
import integrate
import lookups
from replay import tests
import csv
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = target / ("fh_bench" if sys.argv[1:] == ["bench"] else "fh")
work.mkdir(parents=True,exist_ok=True)
if platform.system() == "Darwin":
    for key, tool in [("FH_CLANG","clang"), ("FH_LINKER","ld")]:
        os.environ[key] = subprocess.check_output(["xcrun", "-f", tool], text=True).strip()
    (work/"bin").mkdir(exist_ok=True)
    ar = work/"bin/ar"
    ar.unlink(missing_ok=True)
    shutil.copy("oracle/clang", work/"bin/clang")
    os.environ["PATH"] = str(ar.parent) + os.pathsep + os.environ["PATH"]
laser = os.environ["LASER"]
stock = work / "stock"
reference = None if sys.argv[1:] == ["build"] else Path(os.environ["RUST_TREE"]).resolve()/"store"
pin = os.environ.get("LASER_PIN")
if "KPORT" in os.environ and "LASER_PIN" not in os.environ:
    source = Path(os.environ["KPORT"])/"compiler-pin"
    if source.exists():
        pin = source.read_text().strip()
evidence = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler_pin=pin, compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                host=platform.platform(), rung1=dict(commands=[]), rung2=dict(commands=[]),
                rung3=dict(commands=[], passed=0))


def toolchain():
    rustc = subprocess.check_output(["rustc","--version"], text=True).strip()
    evidence["rustc"] = rustc
    version = (reference.parent/"rust-toolchain.toml").read_text()
    channel = re.search(r'^channel\s*=\s*"([^"]+)"',version,re.M)
    assert channel and rustc.split()[1] == channel[1], (rustc, version)
    print("Toolchain",rustc, "Laser",pin or evidence["compiler_sha256"],flush=True)


def run(stage, *args, cwd=work, reject=False, inputs=None):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(target), "$CARGO_TARGET_DIR").replace(str(Path.cwd()), "$CRATE")
    invocation = "cd " + str(cwd).replace(str(target), "$CARGO_TARGET_DIR").replace(str(Path.cwd()), "$CRATE") + " && "
    if inputs is not None:
        (work/"inputs.txt").write_text(inputs)
        cmd += " < $CARGO_TARGET_DIR/fh/inputs.txt"
    evidence[stage]["commands"].append(invocation + cmd)
    print(stage, cmd.split(" --json")[0], flush=True)
    p = subprocess.run(args, cwd=cwd, input=inputs, capture_output=True, text=True)
    if (p.returncode != 0) != reject:
        (work/"failure.log").write_text(p.stderr+p.stdout)
        if stage == "joined" and "--json" in args:
            try:
                diagnostics=json.loads(p.stdout).get("entry_diagnostics",[])
            except (ValueError, AttributeError):
                diagnostics=[]
            if diagnostics:
                messages = [f"{d.get('file')}: {d.get('loc')} [{d.get('code')}] {d.get('message')}"
                            for d in diagnostics]
                raise RuntimeError(cmd + "\n" + "\n".join(messages))
        raise RuntimeError(cmd + "\n" + p.stderr[-4000:] + p.stdout[-2000:])
    return p.stdout


def workspace(root):
    # Exact3's full workspace also resolves unrelated git packages.
    # The projected lock retains the versions and checksums from the pin.
    for file in ("Cargo.toml", "Cargo.lock"):
        root.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(Path("oracle")/file, root/file)
    for name in "api files faults collection collection-api conformance web web-host memory file-host sqlite reader".split():
        dest = root/"store"/name
        if dest.exists():
            shutil.rmtree(dest)
        shutil.copytree(reference/name, dest)
    return root/"store/file-host"


def harvest(inputs):
    crate = workspace(stock)
    held = (crate/"src/held_tests.rs").read_text()
    fixture = held.split("fn a_light_request_is_32_entries_and_65_536_request_bytes()", 1)[1].split("\n}", 1)[0]
    pairs = re.findall(r'light\(([0-9_]+), ([0-9_]+)\)', fixture)
    assert len(pairs) == fixture.count("assert!") == 3
    values = ",".join("("+a+","+b+")" for a,b in pairs)
    (crate/"examples/held_inputs.rs").write_text(
        "fn held_inputs()->impl Iterator<Item=(u64,u64)>{[" + values + "].into_iter()}")
    mixed = (crate/"src/service_tests.rs").read_text().split("fn mixed(",1)[1].split("\n}",1)[0]
    with (crate/"examples/held_inputs.rs").open("a") as f:
        f.write("\nfn mixed("+mixed+"\n}\n")
    shutil.copyfile("oracle/vectors.rs", crate/"examples/fh_vectors.rs")
    with (crate/"Cargo.toml").open("a") as f:
        f.write('\n[[example]]\nname="fh-vectors"\npath="examples/fh_vectors.rs"\n')
    return run("rung2", "cargo", "run", "--offline", "--locked", "--release",
               "-p", "exact-store-file-host", "--features", "observe", "--example", "fh-vectors", cwd=stock, inputs=inputs)


def replay(raw, code, name, reject=False):
    src = work/(name+".lsrk")
    src.write_text(raw+"\n"+code)
    result = json.loads(run("rung2", laser, "test", src, "--json", "--native-timeout-ms", "3600000", reject=reject))
    assert result["test_report_version"]==2 and not result["entry_errors"],name
    entry,=result["entries"]
    assert Path(entry["path"])==src and entry["status"]=="complete",(name,entry["status"])
    if reject:
        assert result["failed"] > 0, result
        return result["failed"]
    assert result["ok"] and result["passed"] == code.count("pub fn test_fh_") > 0
    assert set(result["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    evidence["rung2"].update(tests=result["passed"], arms=result["arms"])


def build(raw):
    source = work/"host.lsrk"
    source.write_text(raw)
    proof = json.loads(run("rung1", laser, "verify", source, "--lean", "--json"))
    assert proof["ok"] and proof["lean_certify_ok"], proof
    assert not proof["counterexamples"], proof["counterexamples"]
    approved = proof["lean_approved_sites"]
    evidence["rung1"].update(verified_functions=proof["verified_fns"], total_functions=proof["total_fns"],
                             counterexamples=proof["counterexamples"], approved=approved,
                             residual=proof["lean_total_sites"]-approved)
    (work/"lean.json").write_text(json.dumps(proof,indent=2)+"\n")
    run("rung1", laser, "build", source, "--release", "--lean", "--emit-abi", work,
        "--static-lib", work/"libfh.a")


def sources():
    shutil.copyfile("types.lsrk", work/"types.lsrk")
    providers = ["vendor/web/types.lsrk", "vendor/api/store.lsrk"]
    files = [f if f.startswith("vendor/") else "core/"+f
             for f in Path("core/join.txt").read_text().splitlines()]
    raw = 'from "types.lsrk" import FhService, FhCharge, FhRequest, FhBounds, FhCount, FhNames, FhFault, FhIo, FhCounters\n'
    for f in providers:
        raw += "\n".join(line for line in Path(f).read_text().splitlines() if line.startswith("const "))+"\n"
    for f in files:
        raw += Path(f).read_text()+"\n"
    evidence.update(sources=["types.lsrk"]+providers+files, sha256=hashlib.sha256(
        (Path("types.lsrk").read_text()+raw).encode()).hexdigest())
    names = re.findall(r"^(?:pub )?(?:const|record|fn|sum|owner) (\w+)", raw, re.M)
    assert len(names)==len(set(names)), "duplicate declaration"
    assert set(re.findall(r"\b(fh_\w+)\(", raw)).issubset(names), "unresolved K call"
    return raw


def check():
    toolchain()
    raw = sources()
    build(raw)
    counts, distinct = capture.capture(work/"tap", workspace, run)
    evidence["rung2"].update(observed=counts, distinct=len(distinct))
    vectors = harvest("\n".join(distinct)+"\n")
    (work/"vectors.txt").write_text(vectors)
    rows = vectors.splitlines()
    boundary, observed = rows[:-len(distinct)], rows[-len(distinct):]
    assert boundary == Path("oracle/vectors.txt").read_text().splitlines(), "fixture vectors changed"
    answers = dict(zip(distinct, observed))
    assert all(answers[k].startswith(k+" ") for k in distinct)
    trace = []
    for line in (work/"tap/calls.txt").read_text().splitlines():
        name, key = line.split(" ", 1)
        trace.append(name+" "+answers[key])
    saved = ("\n".join(trace)+"\n").encode()
    assert gzip.decompress(Path("oracle/service.txt.gz").read_bytes()) == saved, "service trace changed"
    extra = core.harvest(work,workspace,run)
    assert extra == Path("core/oracle/vectors.txt").read_text(), "fault or name vectors changed"
    evidence["rung2"].update(fault_and_names=len(extra.splitlines()),
                             core_sha256=hashlib.sha256(extra.encode()).hexdigest())
    ordered = boundary + extra.splitlines() + [row.split(" ",1)[1] for row in trace]
    evidence["rung2"].update(vectors=len(ordered), boundary_and_seeded=len(boundary),
                             trace_sha256=hashlib.sha256(saved).hexdigest(),
                             fixture_sha256=hashlib.sha256(Path("oracle/vectors.txt").read_bytes()).hexdigest(),
                             rejected={})
    replay(raw, tests(ordered), "replay")
    mutations.sweep(Path("core"),raw,[
        (Path("oracle/mutations.tsv"),tests(boundary),""),
        (Path("core/oracle/mutations.tsv"),tests(extra.splitlines()),"")],evidence,replay)
    print("Three arms passed", len(ordered), "vectors. Mutations rejected", len(evidence["rung2"]["rejected"]), flush=True)
    info = evidence["rung3"]
    info.update(scope="core pacing, selected native names and numbered fault operations", whole_crate=False)
    root = integrate.prepare(work, workspace, run, info)
    integrate.suite(work, root, False, run, info)
    integrate.suite(work, root, True, run, info)
    integrate.suite(work, root, False, run, info, hourly=True)
    integrate.hourly_errors(work, root, run, info)
    lookups.check(work, root, run, info)
    core.generated(work, workspace, run, info)
    bypass.check(work, root, run, info)


def bench():
    toolchain()
    import measure
    build(sources())
    measure.benchmark(work, workspace, run, evidence)


if __name__ == "__main__":
    if sys.argv[1:] == ["build"]:
        build(sources())
    elif sys.argv[1:] == ["bench"]:
        bench()
    elif sys.argv[1:]:
        raise SystemExit("usage: ./check.sh [build|bench]")
    else:
        try:
            check()
        except Exception as e:
            evidence["failure"] = str(e)
            raise
        finally:
            Path("core/evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
