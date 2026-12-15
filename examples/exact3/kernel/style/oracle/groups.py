"""Join production sources once. Run group checks in disposable copies."""
import csv, hashlib, re, shutil, subprocess, os
from pathlib import Path


def groups():
    with open("GROUPS.tsv") as stream:
        reader = csv.DictReader(stream,delimiter="\t")
        assert reader.fieldnames == ["group","paths","needs","ready","state"]
        names = set()
        paths = []
        for row in reader:
            name = row["group"]
            assert re.fullmatch("[a-z0-9_]+",name) and name not in names
            deps = set(row["needs"].split(","))-{"-"}
            assert deps<=names, (name,deps-names)
            assert row["ready"] in ("yes","no") and row["state"] in ("done","lead","open")
            names.add(name)
            assigned=row["paths"].split(",")
            paths.extend(assigned)
            owner=Path(".") if name=="storage" else Path(name)
            ledger=owner/"coverage.csv"
            if ledger.is_file():
                with ledger.open() as table:
                    assert sorted(assigned)==sorted(r["rust_path"] for r in csv.DictReader(table)), name
            elif row["state"]!="open":
                raise ValueError(f"missing coverage for {name}")
            yield name
    assert len(set(paths))==len(paths)==80


def group_paths(g):
    manifest = g/"SOURCES.txt"
    if not manifest.exists():
        return sorted(g.glob("*.lsrk"))
    listed = []
    for line in manifest.read_text().splitlines():
        path = line.partition("#")[0].strip()
        if not path:
            continue
        item = g/path
        if not item.is_file() or item.suffix!=".lsrk" or g.resolve() not in item.resolve().parents:
            raise ValueError(f"{manifest}: invalid source {path}")
        listed.append(item)
    return listed


def prepare(work, report, full):
    modules = []
    checks = []
    for name in groups():
        group = Path(name)
        if not group.is_dir():
            continue
        sources = group_paths(group)
        modules.extend(str(p.with_suffix("")) for p in sources)
        report[name] = dict(sources=[str(p) for p in sources],check="pending")
        if full and (group/"check.sh").exists():
            checks.append(name)
    if checks:
        root = work/"writers"
        if root.exists():
            shutil.rmtree(root)
        shutil.copytree(Path.cwd(),root,ignore=shutil.ignore_patterns(".git","__pycache__","target"))
        for name in checks:
            group = root/name
            log = work/(name+".log")
            env = os.environ.copy()
            env["KS_JOINED_CHECK"]="1"
            env["GIT_DIR"]=subprocess.check_output(["git","rev-parse","--absolute-git-dir"],text=True).strip()
            env["CARGO_TARGET_DIR"]=str(work/"targets"/name)
            env["LASER_CACHE_DIR"]=str(work/"cache"/name)
            for k in ("CARGO_TARGET_DIR","LASER_CACHE_DIR"):
                Path(env[k]).mkdir(exist_ok=True,parents=True)
            with log.open("wb") as out:
                status = subprocess.run(["bash","check.sh"],cwd=group,env=env,
                                        stdout=out,stderr=subprocess.STDOUT).returncode
            evidence=group/"evidence.json"
            entry=report[name]
            entry.update(command=f"cd {name} && bash check.sh",exit=status,check="failed" if status else "passed")
            if status:
                entry["output"]=log.read_text(errors="replace")[-3000:]
                print(name,entry["output"],flush=True)
            elif (group/"joined.json").is_file():
                import json
                entry["focused"]=json.loads((group/"joined.json").read_text())
            elif evidence.is_file():
                entry["evidence_sha256"]=hashlib.sha256(evidence.read_bytes()).hexdigest()
    return modules


def declared(body):
    names = set()
    for name in re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)",body):
        if name in names:
            raise ValueError("duplicate K declaration "+name)
        names.add(name)
    # An unresolved call can return zero without a diagnostic on dc92ac9b.
    code = re.sub(r'b?"(?:\\.|[^"\\])*"|//[^\n]*','',body)
    called = set(re.findall(r"\b((?:[Kk]s|ks_|num_|base_)[A-Za-z0-9_]*)\s*\(",code))
    if called-names:
        raise ValueError("unresolved K calls "+", ".join(sorted(called-names)))
