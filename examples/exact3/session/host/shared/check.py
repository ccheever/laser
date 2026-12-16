"""Build an independent K consumer. No Rust tree or global checkout required."""
import csv, hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path(__file__).resolve().parent
out = Path(os.environ.get("CARGO_TARGET_DIR") or tempfile.mkdtemp(prefix="host-shared-")).resolve()
out.mkdir(parents=True, exist_ok=True)
mode = sys.argv[1] if len(sys.argv)>1 else "check"
focus = sys.argv[2] if len(sys.argv)>2 else None
laser = os.environ["LASER"]

def sha(data):
    return hashlib.sha256(data).hexdigest()


def mutation_report(inputs, cases):
    manifest = root/"mutations/manifest.json"
    data = json.loads(manifest.read_text())
    assert data["pin"] == os.environ["K_PIN"] and data["seed"] == 1
    assert set(data["modules"]) == {p.stem for p in root.glob("host_*.lsrk") if p.stem != "host_codec"}
    counts = {}
    for stem, sample in data["modules"].items():
        for name, digest in sample["inputs"].items():
            if name.startswith("host_"):
                assert inputs[name] == digest, name
        assert stem+".lsrk" in sample["inputs"]
        assert inputs[f"tests/{stem}.lsrk"] == sample["final_tests"]
        tsv = root/"mutations"/(stem+".tsv")
        assert sha(tsv.read_bytes()) == sample["sample"]
        with tsv.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows) == 40
        lines = (root/(stem+".lsrk")).read_text().splitlines()
        for row in rows:
            assert row["file"] == stem+".lsrk"
            assert row["result"] in ("SURVIVED", "refused")
            assert lines[int(row["line"])-1].strip().startswith(row["source"].strip())
        pending = {i for i, row in enumerate(rows) if row["result"] == "SURVIVED"}
        for probe in sample["rechecks"]:
            index = probe["index"]
            pending.remove(index)
            row = rows[index]
            assert probe["line"] == int(row["line"])
            assert lines[probe["line"]-1].startswith(row["was"], probe["column"]-1)
            assert probe["test"] in cases and probe["runner"] in ("laser test", "laser run")
        assert not pending
        counts[stem] = dict(sampled=len(rows), refused=sum(r["result"]=="refused" for r in rows),
                            refused_after_new_tests=len(sample["rechecks"]))
    return dict(manifest=sha(manifest.read_bytes()), samples=counts)


def check(dest):
    report = dict(inputs={})
    def run(*args):
        p = subprocess.run([laser,*args],cwd=dest,env=dict(os.environ,TMPDIR=str(dest)),
                           text=True, capture_output=True)
        if p.returncode:
            sys.exit((p.stdout+p.stderr)[-2200:])
        return p.stdout.strip()

    sources = sorted(root.glob("host_*.lsrk"))
    tests = sorted((root/"tests").glob((focus or "*")+".lsrk"))
    body = "\n".join(p.read_text() for p in tests)
    used = set(re.findall(r"\b\w+", body))
    imports = []
    for path in sources:
        shutil.copyfile(path, dest/path.name)
        names = re.findall(r"^pub (?:record|fn) (\w+)", path.read_text(), re.M)
        names = [n for n in names if n in used]
        if names:
            imports.append(f'from "{path.name}" import '+", ".join(names))
    for p in [*sources, *tests, root/"check.py", root/"wasm.js"]:
        report["inputs"][str(p.relative_to(root))] = sha(p.read_bytes())
    text = "\n".join(imports)+"\n\n"+body
    cases = re.findall(r"^pub fn (test_\w+)\(\) -> bool:",text,re.M)
    assert len(set(cases))==len(cases)>0
    if mode == "check":
        report["mutations"] = mutation_report(report["inputs"], cases)
    src = "consumer.lsrk"
    if mode == "fast":
        text += "\npub fn shared_replay() -> u32:\n\tfacets fuel\n"
        text += "".join(f"\tif not {case}(): return {i+1}\n" for i,case in enumerate(cases))
        text += "\treturn 0\n"
    (dest/src).write_text(text)
    if mode == "fast":
        failure=int(run("run",src,"--entry","shared_replay"))
        if failure:
            sys.exit(cases[failure-1])
        return
    if mode=="wasm":
        run("build",src,"--target=wasm32","-o","consumer.wasm")
        n=subprocess.check_output(["node",root/"wasm.js",dest/"consumer.wasm"],text=True)
        assert int(n.split()[-1])==len(cases)
        return
    report["compiler"]=run("--version")
    assert "git="+os.environ["K_PIN"] in report["compiler"]
    report["consumer"]=sha(text.encode())
    v=json.loads(run("test",src,"--native-timeout-ms","3600000","--json"))
    entry,=v["entries"]
    assert entry["path"]==src and entry["status"]=="complete"
    assert v["test_report_version"]==2 and v["ok"] and not v["entry_errors"]
    assert set(v["arms"])=={"pilot","native-o3","native-asan-ubsan"}
    assert v["passed"]==len(cases) and not v["failed"] and not v["fuel_exhausted"]
    assert {t["name"] for t in entry["tests"] if t["status"]=="passed"}==set(cases)
    print("Shared consumer",v["passed"],v["arms"],flush=True)
    if mode=="test":
        return
    report.update(cases=cases,arms=v["arms"])
    for target in ("native64","wasm32"):
        verdict=json.loads(run("verify",src,"--lean","--target="+target,"--json"))
        assert verdict["ok"] and verdict["lean_certify_ok"]
        n=verdict["lean_approved_sites"]
        report[target]=dict(approved=n,residual=verdict["lean_total_sites"]-n)
    run("build",src,"--lean","--release","--emit-abi",".","--static-lib","libconsumer.a")
    run("build",src,"--lean","--release","--target=wasm32","-o","consumer.wasm")
    report["wasm"]=int(subprocess.check_output(["node",root/"wasm.js",dest/"consumer.wasm"],text=True).split()[-1])
    assert report["wasm"]==len(cases)
    evidence=out/"host-shared.json"
    evidence.write_text(json.dumps(report,indent=2)+"\n")
    print("Shared Wasm",report["wasm"],"report",evidence)


if __name__=="__main__":
    if mode=="check":
        subprocess.run([sys.executable,"-B",root.parent/"oracle/export_codec.py"],check=True)
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        check(Path(tmp))
