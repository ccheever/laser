"""Reproduce the native mutation sweep and bind each result to the tested join."""
import csv, hashlib, json, os, shutil, subprocess
from pathlib import Path
import fast, run, compiler

root = Path("shapes")
here = root/"oracle"
files = (root/"SOURCES.txt").read_text().splitlines()


def digest(b):
    return hashlib.sha256(b).hexdigest()


def inputs(pin,body,tests):
    paths = [root/p for p in files+["SOURCES.txt"]]
    paths.extend(here/p for p in ["run.py","fast.py","provider.py","replay.lsrk","vectors.txt",
                                  "mutations.tsv","sweep.py","compiler.py"])
    paths.extend([Path("oracle/focus.py"),Path("types.lsrk"),Path("shared/records.lsrk"),Path("words.lsrk"),Path("ratio.lsrk")])
    paths.extend(p for p in Path("vendor").rglob("*.lsrk"))
    paths.extend(Path(".").glob("*/oracle/inputs.py"))
    hashes = {str(p):digest(p.read_bytes()) for p in sorted(paths)}
    return dict(compiler_pin=pin,joined=digest(body.encode()),tests=digest(tests.encode()),
                files=digest(json.dumps(hashes,sort_keys=True).encode()))


def generate(pin, output):
    results = output/"sweeps.tsv"
    cache = output/"sweep.json"
    body,tests = run.code(),run.tests()
    stamp = inputs(pin,body,tests)
    quick = "python3 -B shapes/oracle/fast.py"
    cmd = "python3 -B shapes/oracle/run.py"
    work = Path(os.environ["TMPDIR"])/"sweeps"
    work.mkdir(parents=True,exist_ok=True)
    records = []
    commands = []
    for name in files:
        out = work/(name+".tsv")
        args = ["kmutate",str(root/name),"--root",".","--jobs","2","--max","40","--seed","1","--fast",quick,"--run",cmd]
        commands.append(args)
        result = subprocess.run(args+["--out",out])
        assert result.returncode in (0,1)
        with out.open() as f:
            rows = list(csv.DictReader(f,delimiter="\t"))
        assert len(rows)==40 and all(r["file"]==str(root/name) for r in rows)
        records.extend(rows)
    path = work/"fault.lsrk"
    assert fast.replay(path,body,tests) is None
    from concurrent.futures import ThreadPoolExecutor
    def seed(row):
        name,a,b=row
        assert body.count(a)==1 and a!=b,name
        failure=fast.replay(work/(name+".lsrk"),body.replace(a,b),tests)
        assert failure, name
        return name,failure
    with (here/"mutations.tsv").open() as f, ThreadPoolExecutor(max_workers=2) as pool:
        faults=dict(pool.map(seed,csv.reader(f,delimiter="\t")))
    assert stamp==inputs(pin,run.code(),run.tests())
    with results.open("w") as out:
        writer=csv.DictWriter(out,fieldnames=records[0].keys(),delimiter="\t",lineterminator="\n",quoting=csv.QUOTE_NONE,quotechar=None)
        writer.writeheader()
        writer.writerows(records)
    cache.write_text(json.dumps(dict(inputs=stamp,commands=commands,refused=faults,
                                     sweep_sha256=digest(results.read_bytes())),indent=2)+"\n")


def validate(pin, output=here):
    results = output/"sweeps.tsv"
    cache = output/"sweep.json"
    info=json.loads(cache.read_text())
    assert info["inputs"]==inputs(pin,run.code(),run.tests()), "refresh with ./check.sh sweep"
    assert info["sweep_sha256"]==digest(results.read_bytes())
    with (here/"mutations.tsv").open() as f:
        names=[r[0] for r in csv.reader(f,delimiter="\t")]
    assert names==list(info["refused"]) and all(info["refused"].values())
    with (root/"mutation-survivors.tsv").open() as f:
        reasons={(r["file"],r["line"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    with results.open() as f:
        records=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
    assert all(r["result"] in ("refused","SURVIVED") for r in records)
    survivors=[(Path(r["file"]).name,r["line"]) for r in records if r["result"]=="SURVIVED"]
    assert set(survivors)==reasons,(survivors,reasons)
    assert all(sum(r["file"]==str(root/name) for r in records)==40 for name in files)
    return dict(refused=names,mutation_cache=digest(cache.read_bytes()),sweep=dict(
        seeded=len(records),refused=len(records)-len(survivors),equivalent=len(survivors),
        commands=info["commands"],inputs=info["inputs"]))


if __name__=="__main__":
    pin=compiler.revision(subprocess.check_output([os.environ["LASER"],"--version"],text=True))
    output=Path(os.environ["CARGO_TARGET_DIR"])/"ks-shapes"/"mutation"
    output.mkdir(parents=True,exist_ok=True)
    print("Mutation evidence",output,flush=True)
    generate(pin,output)
    print(validate(pin,output))
