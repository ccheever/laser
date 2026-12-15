"""Rebuild the unmodified store subset in scratch and replay private calls."""
import csv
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

lane = Path(os.environ["LANE_ROOT"])
work = lane / "scratch/fh"
work.mkdir(exist_ok=True)
if platform.system() == "Darwin":
    (work/"bin").mkdir(exist_ok=True)
    ar = work/"bin/ar"
    ar.unlink(missing_ok=True)
    ar.symlink_to(shutil.which("llvm-ar"))
    shutil.copy("oracle/clang", work/"bin/clang")
    os.environ["PATH"] = str(ar.parent) + os.pathsep + os.environ["PATH"]
laser = os.environ["LASER"]
stock = work / "stock"
reference = lane / "rust/store"
evidence = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler_pin=(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip(),
                host=platform.platform(), rung1=dict(commands=[]), rung2=dict(commands=[]),
                rung3=dict(commands=[], passed=0))


def run(stage, *args, cwd=work, reject=False):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    evidence[stage]["commands"].append(cmd)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if (p.returncode != 0) != reject:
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


def harvest():
    crate = workspace(stock)
    held = (crate/"src/held_tests.rs").read_text()
    fixture = held.split("fn a_light_request_is_32_entries_and_65_536_request_bytes()", 1)[1].split("\n}", 1)[0]
    pairs = re.findall(r'light\(([0-9_]+), ([0-9_]+)\)', fixture)
    assert len(pairs) == fixture.count("assert!") == 3
    values = ",".join("("+a+","+b+")" for a,b in pairs)
    (crate/"examples/held_inputs.rs").write_text(
        "fn held_inputs()->impl Iterator<Item=(u64,u64)>{[" + values + "].into_iter()}")
    shutil.copyfile("oracle/vectors.rs", crate/"examples/fh_vectors.rs")
    with (crate/"Cargo.toml").open("a") as f:
        f.write('\n[[example]]\nname="fh-vectors"\npath="examples/fh_vectors.rs"\n')
    return run("rung2", "cargo", "run", "--offline", "--locked", "--release",
               "-p", "exact-store-file-host", "--features", "observe", "--example", "fh-vectors", cwd=stock)


def tests(rows):
    code = []
    for i,row in enumerate(rows):
        name,*args = row.split()
        if name == "unit":
            answer = f"fh_unit()=={args[0]}"
        else:
            assert name == "light"
            a,b,expected = args
            answer = f"fh_light(bytes: {a}, entries: {b})=={['false','true'][int(expected)]}"
        code.append(f"@export_abi\npub fn test_fh_{name}_{i}() -> bool:\n\treturn {answer}\n")
    return "\n".join(code)


def replay(raw, code, name, reject=False):
    src = work/(name+".lsrk")
    src.write_text(raw+"\n"+code)
    result = json.loads(run("rung2", laser, "test", src, "--json", reject=reject))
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
    approved = proof["lean_approved_sites"]
    evidence["rung1"].update(functions=proof["verified_fns"], approved=approved,
                             residual=proof["lean_total_sites"]-approved)
    run("rung1", laser, "build", source, "--release", "--lean", "--emit-abi", work,
        "--static-lib", work/"libfh.a")


def check():
    shutil.copyfile("types.lsrk", work/"types.lsrk")
    files = ["vendor/web/types.lsrk", "A/pool.lsrk", "A/request.lsrk"]
    raw = 'from "types.lsrk" import FhRequest\n' + "\n".join(Path(p).read_text() for p in files)
    evidence.update(sources=["types.lsrk"]+files, sha256=hashlib.sha256(
        (Path("types.lsrk").read_text()+raw).encode()).hexdigest())
    vectors = harvest()
    (work/"vectors.txt").write_text(vectors)
    assert vectors == Path("oracle/vectors.txt").read_text(), "Rust reference output changed"
    rows = vectors.splitlines()
    evidence["rung2"].update(vectors=len(rows), rejected={})
    code = tests(rows)
    build(raw)
    replay(raw, code, "replay")
    for name,a,b in csv.reader(Path("oracle/mutations.tsv").read_text().splitlines(), delimiter="\t"):
        assert raw.count(a) == 1
        n = replay(raw.replace(a,b), code, name, True)
        evidence["rung2"]["rejected"][name] = n
    print("Three arms passed", len(rows), "vectors. Mutations rejected", len(evidence["rung2"]["rejected"]))


if __name__ == "__main__":
    try:
        check()
    except Exception as e:
        evidence["failure"] = str(e)
        raise
    finally:
        Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")
