"""Reproduce the sweeps and bind their results to the tested join and vectors."""
import csv, hashlib, json, os, subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import fast, run, compiler, clip_replay

root = Path("shapes")
here = root/"oracle"
files = (root/"SOURCES.txt").read_text().splitlines()


def digest(b):
    return hashlib.sha256(b).hexdigest()


def inputs(pin):
    paths = [root/p for p in files+["SOURCES.txt"]]
    paths.extend(here/p for p in ["run.py","fast.py","provider.py","replay.lsrk","vectors.txt"])
    paths.extend([Path("oracle/focus.py"),Path("types.lsrk"),Path("shared/records.lsrk"),Path("words.lsrk"),Path("ratio.lsrk")])
    paths.extend(p for p in Path("vendor").rglob("*.lsrk"))
    paths.extend(Path(".").glob("*/oracle/inputs.py"))
    hashes = {str(p):digest(p.read_bytes()) for p in sorted(paths)}
    shared = dict(compiler_pin=pin,joined=digest(run.code().encode()),tests=digest(run.tests().encode()),
                  files=digest(json.dumps(hashes,sort_keys=True).encode()))
    # Extension inputs are read only by the clip sweep and the manual controls.
    extension = {p:digest((here/p).read_bytes()) for p in ("clip_tests.lsrk","clip_replay.py")}
    driver = {p:digest((here/p).read_bytes()) for p in ("compiler.py","mutations.tsv","sweep.py")}
    return dict(**shared,clip=extension,controls=driver)


def command(name):
    quick = "python3 -B shapes/oracle/fast.py"
    cmd = "python3 -B shapes/oracle/run.py"
    if name=="clip.lsrk":
        cmd = "python3 -B shapes/oracle/clip_replay.py"
        quick = cmd+" --fast"
    return ["kmutate",str(root/name),"--root",".","--jobs","2","--max","40","--seed","1","--fast",quick,"--run",cmd]


def controls(work):
    body,tests = run.code(),clip_replay.tests()
    assert fast.replay(work/"control.lsrk",body,tests) is None
    def seed(row):
        name,a,b=row
        assert body.count(a)==1 and a!=b,name
        failure=fast.replay(work/(name+".lsrk"),body.replace(a,b),tests)
        assert failure, name
        return name,failure
    with (here/"mutations.tsv").open() as f, ThreadPoolExecutor(max_workers=2) as pool:
        return dict(pool.map(seed,csv.reader(f,delimiter="\t")))


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))


def publish(output,stamp,records,faults):
    assert stamp==inputs(stamp["compiler_pin"])
    results = output/"sweeps.tsv"
    with results.open("w") as out:
        writer=csv.DictWriter(out,fieldnames=records[0].keys(),delimiter="\t",lineterminator="\n",quoting=csv.QUOTE_NONE,quotechar=None)
        writer.writeheader()
        writer.writerows(records)
    cache=dict(inputs=stamp,commands=[command(n) for n in files],refused=faults,
               sweep_sha256=digest(results.read_bytes()))
    (output/"sweep.json").write_text(json.dumps(cache,indent=2)+"\n")


def generate(pin, output):
    stamp = inputs(pin)
    work = Path(os.environ["TMPDIR"])/"sweeps"
    work.mkdir(parents=True,exist_ok=True)
    records = []
    previous = json.loads((here/"sweep.json").read_text())
    old = previous["inputs"]
    same = all(old.get(k)==stamp[k] for k in ("compiler_pin","joined","tests","files"))
    if same:
        assert previous["sweep_sha256"]==digest((here/"sweeps.tsv").read_bytes())
    for name in files:
        args = command(name)
        if same and args in previous["commands"] and (name!="clip.lsrk" or old.get("clip")==stamp["clip"]):
            rows = [r for r in read(here/"sweeps.tsv") if r["file"]==str(root/name)]
        else:
            out = work/(name+".tsv")
            out.unlink(missing_ok=True)
            result = subprocess.run(args+["--out",out])
            assert result.returncode in (0,1)
            rows = read(out)
        assert len(rows)==40 and all(r["file"]==str(root/name) for r in rows)
        records.extend(rows)
    faults = previous["refused"] if stamp==old else controls(work)
    publish(output,stamp,records,faults)


def validate(pin, output=here):
    results = output/"sweeps.tsv"
    cache = output/"sweep.json"
    info=json.loads(cache.read_text())
    assert info["inputs"]==inputs(pin), "refresh with ./check.sh sweep"
    assert info["commands"]==[command(n) for n in files]
    assert info["sweep_sha256"]==digest(results.read_bytes())
    with (here/"mutations.tsv").open() as f:
        names=[r[0] for r in csv.reader(f,delimiter="\t")]
    assert names==list(info["refused"]) and all(info["refused"].values())
    reasons={(r["file"],r["line"]) for r in read(root/"mutation-survivors.tsv") if r["reason"]}
    records=read(results)
    assert all(r["result"] in ("refused","SURVIVED") for r in records)
    survivors=[(Path(r["file"]).name,r["line"]) for r in records if r["result"]=="SURVIVED"]
    assert sorted(survivors)==sorted(reasons),(survivors,reasons)
    assert len(records)==40*len(files)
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
