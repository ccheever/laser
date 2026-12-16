"""Reproduce directed refusals and bind recorded sweeps to the tested inputs."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

from replay import checked_report, fast_run, joined, test_command


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def inputs(pin):
    files = ["order", *Path("order").read_text().splitlines(),
             "oracle/vectors.lsrk", "oracle/private.lsrk", "oracle/replay.py",
             "oracle/mutations.tsv", "oracle/sweeps.py"]
    return dict(compiler_pin=pin, sha256={name: digest(name) for name in files})


def directed(raw):
    sources = {n: Path(n).read_text() for n in Path("order").read_text().splitlines()}
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        old, new, *where = line.split("\t")
        assert where in ([],["last"]) and old != new
        before, match, after = raw.rpartition(old) if where else raw.partition(old)
        assert match and (not where or old in before), old
        modules = [name for name,text in sources.items() if old in text]
        yield modules[-1 if where else 0], line, before + new + after


def record(pin):
    raw = joined()
    tests = Path("oracle/vectors.lsrk").read_text()+"\n"+Path("oracle/private.lsrk").read_text()
    target = Path(os.environ["CARGO_TARGET_DIR"])
    target.mkdir(parents=True, exist_ok=True)
    data = inputs(pin)
    jobs = int(os.environ.get("SESSION_MUTATION_JOBS","1"))
    assert jobs in (1,2)

    def run(item):
        module, line, program = item
        with tempfile.TemporaryDirectory(dir=target) as work:
            source = Path(work)/"cases.lsrk"
            try:
                failure = fast_run(source, program, tests, module)
            except RuntimeError:
                # A bounds fault can stop the fast driver. Require a complete
                # three-arm report with an actual failing test in that case.
                if not line:
                    raise
                failure = None
            if not line:
                assert not failure, (module,failure)
                return
            stage = "fast"
            if not failure:
                source.write_text(program+tests)
                p = subprocess.run(test_command(os.environ["LASER"],source),
                                   capture_output=True, text=True)
                assert p.returncode == 1, (line,p.stdout[-300:],p.stderr[-300:])
                report = checked_report(source,p.stdout,tests.count("pub fn test_"),mutant=True)
                failure = next(t["name"] for t in report["entries"][0]["tests"] if t["status"]=="failed")
                stage = "test"
            print(module, stage, failure, line[:60], flush=True)
            return [line,module,stage,failure]

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        modules = sorted({m for m,_,_ in directed(raw)})
        list(pool.map(run, ((m,None,raw) for m in modules)))
        data.update(jobs=jobs, baselines=modules, results=list(pool.map(run,directed(raw))))
    assert inputs(pin)["sha256"] == data["sha256"]
    path = target/("directed-"+Path.cwd().name+".json")
    path.write_text(json.dumps(data,indent=2)+"\n")
    print(path)


def verify(pin, raw):
    data = json.loads(Path("oracle/directed.json").read_text())
    for key,value in inputs(pin).items():
        assert data[key] == value, ("stale directed sweep",key)
    faults = [(line,m) for m,line,_ in directed(raw)]
    assert faults == [(line,m) for line,m,_,_ in data["results"]]
    assert data["baselines"] == sorted({m for _,m in faults})
    tests = Path("oracle/vectors.lsrk").read_text()+Path("oracle/private.lsrk").read_text()
    assert all(stage in ("fast","test") and "fn "+name+"(" in tests
               for _,_,stage,name in data["results"])
    sample = json.loads(Path("oracle/sweep.json").read_text())
    assert sample["compiler_pin"] == pin and sample["sha256"] == data["sha256"]
    assert sample["results_sha256"] == digest("oracle/review971.tsv")
    rows = Path("oracle/review971.tsv").read_text().splitlines()[1:]
    assert rows and len(rows)==sample["faults"]
    for row in rows:
        name, number, _, _, _, result, _, text = row.split("\t",7)
        assert text.strip() == Path(name).read_text().splitlines()[int(number)-1].strip()
        assert result == "refused" or (result == "SURVIVED" and
            name+"\t"+number+"\t" in Path("mutation-survivors.tsv").read_text())
    print("Verified recorded refusals",len(faults),"and sampled faults",len(rows),flush=True)
    return dict(directed_sha256=digest("oracle/directed.json"), sampled_sha256=digest("oracle/sweep.json"),
                sampled=len(rows), rejected=data["results"], mutation_jobs=data["jobs"])


if __name__=="__main__":
    record(os.environ.get("K_PIN") or os.environ["LASER_PIN"])
