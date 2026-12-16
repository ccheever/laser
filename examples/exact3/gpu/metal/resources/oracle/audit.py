"""Run the shared Metal drivers on disposable sources and publish only evidence."""
import csv
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile


def inputs():
    version = subprocess.check_output([os.environ["LASER"], "--version"], text=True).strip()
    commit = re.search(r"\bgit=([0-9a-f]{40})\b", version)
    if not commit or commit[1] != os.environ["K_PIN"]:
        raise RuntimeError(f"unexpected Laser build: {version}")
    rustc = subprocess.check_output(["rustc", "--version"], text=True).strip()
    print(version, rustc, flush=True)
    return version, commit[1], rustc


def coverage():
    source = Path(os.environ["RUST_TREE"])
    with open("coverage.csv") as stream:
        rows = list(csv.DictReader(stream))
    seen = set()
    for row in rows:
        path = row["rust_path"]
        assert path not in seen, path
        seen.add(path)
        count = (source/path).read_bytes().count(b"\n")
        assert count == int(row["rust_lines"]), (path, count)
        if row["kind"] == "test":
            assert row["status"] == "replayed", path
        for provider in row["k_paths"].split():
            assert Path(provider).is_file(), provider
    assert seen
    # In a full checkout, ownership must also be unique across groups.
    exact = Path.cwd().parents[2]
    if (exact/"PORTING.md").is_file():
        for other in exact.rglob("coverage.csv"):
            if other == Path("coverage.csv").resolve():
                continue
            with other.open() as f:
                for row in csv.reader(f):
                    if row and row[0] in seen:
                        raise AssertionError(f"{row[0]} is also claimed by {other}")
    return {row["rust_path"]:dict(lines=int(row["rust_lines"]),status=row["status"],
                                  rung=int(row["rung"])) for row in rows}


def runtime_report(root, data):
    # This is a reachability check, not a claim that every branch was
    # taken. The live binding set comes from positive and negative runs.
    text="\n".join((root/name).read_text() for name in (root/"join.txt").read_text().splitlines())
    exports=set(re.findall(r"^pub fn (gm_\w+)\(",text,re.M))
    bodies=dict(re.findall(r"^(?:pub )?fn (gm_\w+)\(.*?\n((?:\t.*\n|\n)+)",text,re.M))
    assert exports and exports<=bodies.keys()
    if not isinstance(data["rung3"],dict):
        return {"native":"skipped","exports":sorted(exports)}
    calls=data["rung3"]["early_return"]
    direct={entry for names in calls.values() for entry in names}
    assert len(direct)==data["rung3"]["early_returns_refused"]
    reached=set(direct)
    while True:
        helpers={f for name in reached for f in re.findall(r"\b(gm_\w+)\(",bodies.get(name,""))}
        if helpers<=reached: break
        reached.update(helpers)
    # The old packed insertion helper has a differential oracle only.
    # Live archive insertion uses the segmented probe.
    assert exports-reached=={"gm_resources_collect"},sorted(exports-reached)
    return dict(direct=sorted(exports & direct),reachable_from_binding=sorted((exports & reached)-direct),
                differential_only=sorted(exports-reached),shared_bindings=sorted(direct-exports))


def main():
    mode = sys.argv[1] if len(sys.argv)>1 else "check"
    assert mode in ("check","record","harvest")
    root = Path.cwd()
    work = Path(os.environ["TMPDIR"]).resolve()
    laser, commit, rustc = inputs()
    rows = coverage()
    snapshots = root.parents[2]/"base/snapshot"
    if snapshots.is_dir():
        os.environ["GM_BASE_SNAPSHOTS"] = str(snapshots)
    # group.py writes into its current directory. Keep even its interim
    # report outside the source checkout. Never use an old report as input.
    with tempfile.TemporaryDirectory(dir=work, prefix="sources-") as tmp:
        metal = Path(tmp)/"metal"
        def ignore(directory, names):
            return [n for n in names if n in {".git","__pycache__","target"}
                    or (Path(directory)/n).resolve() == work]
        shutil.copytree(root.parent,metal,ignore=ignore)
        group = metal/root.name
        report = group/"evidence.json"
        report.unlink(missing_ok=True)
        def run(script):
            subprocess.run([sys.executable,"oracle/"+script,mode],cwd=group,check=True)
        if mode != "harvest" and platform.system()=="Darwin":
            run("frames.py")
        elif platform.system()!="Darwin":
            print("Skipped Apple Metal frame harvest, SDK observations and Metal/Painter native tests", flush=True)
        run("sweeps.py")
        if mode in ("record","harvest"):
            shutil.copytree(group/"oracle",work/"recorded",dirs_exist_ok=True)
        if mode=="harvest":
            return
        run("integrate.py")
        data=json.loads(report.read_text())
        assert data["compiler"]==commit and data["rustc"]==rustc
        data["laser_version"]=laser
        data["commands"].insert(0,dict(command="$LASER --version",exit=0))
        data["coverage"]=rows
        data["runtime"]=runtime_report(root,data)
        if platform.system()!="Darwin":
            data["skipped"]=["Apple Metal frame harvest","Apple SDK observation",
                             "Metal and Painter native suites","Metal adapter controls"]
            for row in rows.values():
                row["rung"]=min(row["rung"],2)
        dest=work/"evidence.json"
        report.write_text(json.dumps(data,indent=2)+"\n")
        report.replace(dest)
        print("Evidence",dest,flush=True)

if __name__=="__main__":
    main()
