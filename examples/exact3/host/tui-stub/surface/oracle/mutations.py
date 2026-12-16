"""Audit the sample and bind each result to the tested input files."""
import csv
import hashlib
import json
import os
from pathlib import Path
from sources import SURFACE, focused, implementation, read


def report(names, dest):
    folder = Path("surface")
    with (folder / "mutation-survivors.tsv").open() as f:
        allowed = {(r["file"], r["line"], r["change"]) for r in csv.DictReader(f, delimiter="\t")
                   if r["reason"]}
    result = {}
    failures = []
    for key in names:
        source = implementation(key)
        root = dest / key
        before, after = focused(key, read(folder / "oracle/vectors.txt"))
        assert read(root / "prior.txt") == before
        assert read(root / "expected.txt") == after
        assert read(root / source.name) == read(source)
        assert read(root / "types.lsrk") == read("types.lsrk")
        h = hashlib.sha256(os.environ["K_PIN"].encode())
        for part in (read("types.lsrk"), before, read(source), after):
            h.update(part.encode())
        with (dest / (key+".tsv")).open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert rows
        for row in rows:
            assert row["file"] == source.name
            change = row["was"] + " to " + row["became"]
            item = row["file"], row["line"], change
            if row["result"] != "refused" and (row["result"] != "SURVIVED" or item not in allowed):
                failures.append(item)
        result[key] = dict(input_sha256=h.hexdigest(), sampled=len(rows),
                           refused=sum(row["result"] == "refused" for row in rows))
    if failures:
        raise SystemExit(f"Unresolved mutations {failures}")
    print(result)
    if names:
        path = folder / "mutations.json"
        record = json.loads(path.read_text())
        for key in names:
            record["modules"][key] = dict(result[key],compiler=os.environ["K_PIN"])
        path.write_text(json.dumps(record, indent=2)+"\n")


def storage_run(name, dest, files):
    import shutil
    import subprocess
    root = dest / ("mutate-"+name)
    root.mkdir(exist_ok=True)
    source = Path("surface/storage", name+".lsrk")
    tests = Path("surface/oracle", source.name)
    for file in [source, *files]:
        if name != "messages" or file == source:
            shutil.copyfile(file, root / file.name)
    prior = ""
    tail = tests.read_text()
    if name == "transport":
        from transport import walk
        tail = walk()+tail
    elif name == "messages":
        prior = "\n".join(f.read_text() for f in files)+"\n"
    (root/"prior.txt").write_text(prior)
    (root/"expected.txt").write_text(tail)
    cmd = f'. "$LANE_ROOT/lane-env.sh"; cat prior.txt {source.name} expected.txt > cases.lsrk && "$LASER" test cases.lsrk'
    output = dest / (name+".tsv")
    output.unlink(missing_ok=True)
    p = subprocess.run(["kmutate",source.name,"--root",".","--run",cmd,"--out",output],cwd=root)
    assert p.returncode in (0,1)
    storage_report(name,dest,files)


def storage_report(name,dest,files):
    root = dest / ("mutate-"+name)
    source = Path("surface/storage",name+".lsrk")
    tests = Path("surface/oracle", source.name)
    h = hashlib.sha256(os.environ["K_PIN"].encode())
    for file in [source,*files]:
        # For messages the exact concatenated dependency input is
        # checked below. Base and Plan both have a text.lsrk.
        if name != "messages" or file == source:
            assert file.read_bytes()==(root/file.name).read_bytes()
        h.update(file.read_bytes())
    tail = tests.read_text()
    if name == "transport":
        from transport import walk
        tail = walk()+tail
    if name == "messages":
        assert (root/"prior.txt").read_text() == "\n".join(f.read_text() for f in files)+"\n"
    assert tail==(root/"expected.txt").read_text()
    h.update(tail.encode())
    output=dest/(name+".tsv")
    with output.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert rows and all(row["file"] == source.name for row in rows)
    killed = []
    if name in ("registry","transport","messages"):
        h.update(Path("surface/oracle",name+"-limits.txt").read_bytes())
        killed = limits(root,rows,name)
    with Path("surface/mutation-survivors.tsv").open() as f:
        known = {(r["file"], r["line"], r["change"]) for r in csv.DictReader(f, delimiter="\t")
                 if r["reason"]}
    for row in rows:
        key = source.name,row["line"],row["was"]+" to "+row["became"]
        assert row["result"] == "refused" or (row["result"] == "SURVIVED" and (key in known or row["line"] in killed)), key
    path = Path("surface/mutations.json")
    record = json.loads(path.read_text())
    record["modules"][name] = dict(input_sha256=h.hexdigest(), compiler=os.environ["K_PIN"],
                                   sampled=len(rows), refused=sum(row["result"]=="refused" for row in rows)+len(killed),
                                   bounded_refusals=killed)
    path.write_text(json.dumps(record,indent=2)+"\n")


def limits(root, rows, name):
    # Run private refusal tests with two-byte K arenas. If a line has
    # multiple occurrences, challenge every location independently.
    import subprocess
    tests = Path("surface/oracle",name+"-limits.txt").read_text()
    original = (root/(name+".lsrk")).read_text()
    prefix = ""
    if name=="messages":
        loans=[]
        targets={"14","43"}
        prefix=(root/"prior.txt").read_text()
        assert original.count("queue: Arena[PlanValue]=arena_new(0)")==1
        original=original.replace("queue: Arena[PlanValue]=arena_new(0)","queue: Arena[PlanValue]=arena_new(1)")
    elif name=="transport":
        from transport import walk
        tests = walk()+tests
        loans = ["text","output"]
        targets = {"28","33","53","83","95"}
    else:
        loans = ["bytes"]
        targets = {"90","128"}
    limited = original
    for loan in loans:
        before = loan+": Arena[u8]=arena_new(0)"
        assert limited.count(before)==1
        limited = limited.replace(before,loan+": Arena[u8]=arena_new(2)")
    entry = root/"limits.lsrk"
    entry.write_text(prefix+limited+tests)
    subprocess.run([os.environ["LASER"],"test",entry],check=True)
    killed = []
    for row in rows:
        if row["result"]!="SURVIVED" or row["line"] not in targets:
            continue
        lines = limited.splitlines(keepends=True)
        i = int(row["line"])-1
        line = lines[i]
        old = row["was"]
        positions = [pos for pos in range(len(line)) if line.startswith(old,pos)]
        assert positions
        for pos in positions:
            lines[i] = line[:pos]+row["became"]+line[pos+len(old):]
            entry.write_text(prefix+"".join(lines)+tests)
            p=subprocess.run([os.environ["LASER"],"test",entry],text=True,capture_output=True)
            assert p.returncode==1 and "FAIL test_tui_"+name+"_limit" in p.stdout+p.stderr, (lines[i],p)
        killed.append(row["line"])
    return killed
