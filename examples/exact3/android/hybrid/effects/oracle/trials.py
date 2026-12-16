"""Replay a focused graph and bind each sweep to the bytes actually tested."""
import hashlib
import re
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def trial(subject, work, mode, dependencies=()):
    for item in (subject, here/"trial.js", here/"stage.py", *dependencies):
        shutil.copyfile(item, work/item.name)
    files = [subject.name, "trial.js", "stage.py", "prefix.inc", "tests.inc"]
    files.extend(p.name for p in dependencies)
    inputs = {f:digest(work/f) for f in files}
    key = dict(compiler=os.environ["K_PIN"], inputs=inputs)
    ledger = here/(subject.stem+"-mutations.json")
    release = subject.parent==here.parent
    filename = ("effects/" if release else "")+subject.name
    table = here/(subject.stem+".tsv")
    cmd = "python3 stage.py " + subject.name
    if mode == "sweep":
        with tempfile.TemporaryDirectory(dir=work.parent) as temp:
            for name in files:
                shutil.copyfile(work/name, Path(temp)/name)
            args = ["kmutate", subject.name, "--root", ".", "--fast", cmd+" fast",
                    "--run", cmd+" parity", "--max", "40", "--jobs", "2",
                    "--out", str(work/"results.tsv")]
            process = subprocess.run(args,cwd=temp)
            if process.returncode not in (0,1):
                process.check_returncode()
        rows = (work/"results.tsv").read_text().splitlines()
        assert rows and len(rows)>1
        table.write_text(rows[0]+"\n"+"".join(row.replace(subject.name, filename, 1)+"\n" for row in rows[1:]))
        key["results"] = digest(table)
        ledger.write_text(json.dumps(key,indent=2)+"\n")
    else:
        subprocess.run(cmd.split()+["fast"],cwd=work,check=True)
        subprocess.run(cmd.split()+["parity"],cwd=work,check=True)
        result = json.loads((work/"passed.json").read_text())
        assert sorted(result["tests"]) == sorted(json.loads((work/"wasm.json").read_text()))
        if mode == "try":
            return result
    key["results"] = digest(table)
    if json.loads(ledger.read_text()) != key:
        raise SystemExit("changed sweep inputs for " + subject.name)
    import csv
    with table.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))
    assert rows and len(rows)<=40
    lines = subject.read_text().splitlines()
    for r in rows:
        assert r["file"]==filename and lines[int(r["line"])-1].strip()==r["source"]
        assert r["result"] in ("refused","SURVIVED"), r
    survivors = [r for r in rows if r["result"]=="SURVIVED"]
    with (here.parent/"mutation-survivors.tsv").open() as fp:
        known = [r for r in csv.DictReader(fp, delimiter="\t", quoting=csv.QUOTE_NONE)
                 if r["file"]==filename and r["reason"].strip()]
    def identity(r):
        return tuple(r[k] for k in ("line","was","became"))
    if sorted(map(identity,survivors)) != sorted(map(identity,known)):
        raise SystemExit(str(survivors))
    if mode == "sweep":
        return key
    result.update(sweep=key, refused=len(rows)-len(survivors), equivalent=len(survivors), wasm=len(result["tests"]))
    return result


def contracts(mode):
    sys.path.insert(0,str(here/"contracts"))
    import sources
    summary=sources.generate(mode=="record")
    if mode=="record":
        return summary
    (sources.work/"prefix.inc").write_text("")
    run=trial(here/"contracts/scan.lsrk", sources.work, mode)
    return dict(observations=summary, replay=run)



def rollover(work):
    original=(Path(os.environ["RUST_TREE"])/"android/hybrid/src/http.rs").read_text()
    increment=original[original.index("let id = self.next_id;"):original.index("self.exchanges.insert(")]
    probe=(here/"rollover.rs").read_text().replace("// INCREMENT",increment)
    probe=probe.replace("// ADAPTER",(here/"adapter/assign.rs").read_text())
    (work/"rollover.rs").write_text(probe)
    matrix=[]
    for checks in ("yes","no"):
        for debug in ("yes","no"):
            flags=["-C","overflow-checks="+checks,"-C","debug-assertions="+debug]
            subprocess.run(["rustc","--edition=2021","-Awarnings","-O",*flags,"rollover.rs",
                            "-L",".","-l","static=fields","-o","rollover"],cwd=work,check=True)
            count=int(subprocess.check_output(["./rollover",checks],cwd=work))
            assert count==16
            matrix.append(dict(overflow=checks,debug=debug,checks=count))
    return matrix


def clock_reference(work, count):
    tree = Path(os.environ["RUST_TREE"])
    rust = (tree/"android/hybrid/src/deadlines.rs").read_text()
    cap, = re.findall(r"^pub const MAX_CLOCK: f64 = .*;$",
                      (tree/"engine/core-plan/src/state.rs").read_text(), re.M)
    ref = (here/"floats.rs").read_text()
    ref = ref.replace("// MAX_CLOCK", cap)
    ref = ref.replace("// SCHEDULE", rust[rust.index("let now_ms = if"):rust.index("let token = arm.owner;")])
    ref = ref.replace("// WAKE", rust[rust.index("let sample_ms = if"):rust.index("if target_ms <")])
    (work/"float_ref.rs").write_text(ref)
    subprocess.run(["rustc", "--edition=2021", "-O", "-Awarnings", "float_ref.rs",
                    "-L", ".", "-l", "static=fields", "-o", "float_ref"], cwd=work,check=True)
    observed = subprocess.check_output(["./float_ref", str(count)],cwd=work)
    assert int(observed) == count
    return dict(compared=count, inputs=2000, reference=digest(work/"float_ref.rs"),
                edge_vectors=digest(work/"clock.bin"))


def definitions(source):
    start = r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+)"
    items = list(re.finditer(start, source))
    result = {}
    for i,m in enumerate(items):
        end = items[i+1].start() if i+1<len(items) else len(source)
        result[m[1]] = source[m.start():end].rstrip()+"\n"
    return result


def dependencies(program, subject, tests):
    # A subject's own declarations come from the file kmutate edits.
    # Retain exactly the transitive helper and type declarations it uses.
    blocks = definitions(program)
    body = re.sub(r'^from .*\n', '', subject.read_text(), flags=re.M)
    for name in definitions(body):
        del blocks[name]
    seen = set()
    todo = [body, tests]
    while todo:
        for name in re.findall(r"\b\w+\b",todo.pop()):
            if name in blocks and name not in seen:
                seen.add(name)
                todo.append(blocks[name])
    deps = "\n".join(s for n,s in blocks.items() if n in seen)
    imports = []
    for module, names in re.findall(r'^from "([^"]+)" import (.*)$', program, re.M):
        used = [s for s in re.split(r",\s*",names) if re.search(r"\b"+s+r"\b",body+tests+deps)]
        if used:
            imports.append((module, 'from "' + module + '" import ' + ', '.join(used)))
    return "\n".join(line for _,line in imports)+"\n"+deps, [name for name,_ in imports]


def focused(suite, program, work, mode):
    import struct
    sys.path.insert(0,str(here.parents[1]/"oracle"))
    import check as common
    raw = bytearray()
    subject = here.parent/(suite+".lsrk")
    folder = work/("trial-"+suite)
    folder.mkdir(exist_ok=True)
    bodies = definitions((here/"replay.lsrk").read_text())
    if suite=="deadlines":
        tags = {30,31,32}
        compare = clock_reference(work, 4096 if mode=="try" else 1_000_000)
        tests = common.literal("CLOCK_CASES",(work/"clock.bin").read_bytes())
        tests += (here/"clock_edges.lsrk").read_text()
        names = ["clock", "wake_failures", "deadline_storage", "arm_retry", "alarm_loan"]
        tests += bodies["ah_effects_timer"]
        tests += "".join(bodies["test_ah_effects_"+n] for n in names)
        driver = (common.ROOT/"oracle/group.lsrk").read_text().replace("GROUP","effects")
        driver = driver.replace("ah_effects_case(","ah_effects_timer(").replace(", edit st: state.as_mut_slice(), edit store: store.as_mut_slice()", "")
        tests += driver
    elif suite=="carrier":
        tags = {44}
        compare = dict(lookups=sum(x.startswith("44 ") for x in (here/"vectors.txt").read_text().splitlines()))
        tests = (here/"carrier_edges.lsrk").read_text()
        names = ["names", "replies"]
        tests += bodies["ah_effects_named"].replace("\treturn as_u64(ah_local_named",
            "\tvar grant: FixedArray[u64,1]=fixed_new()\n"
            "\tlet name=x.tail(4).take(length)\n"
            "\tlet row=ah_local_lookup(mutations: names.as_slice().take(used),mutation_ends: ends.as_slice().take(count),target: name,names: names.as_slice().take(used),ends: ends.as_slice().take(count),source: name,activation: 7,edit grant: grant.as_mut_slice())\n"
            "\tif as_u64(row)!=scene_wide(b: want,i: 0) or (grant[0]==7)!=(row>=0): return false\n"
            "\treturn as_u64(ah_local_named")
        tests += "".join(bodies["test_ah_effects_"+n] for n in names)
        driver = (common.ROOT/"oracle/group.lsrk").read_text().replace("GROUP","effects")
        tests += driver.replace("ah_effects_case(tag:, ", "ah_effects_named(").replace(", edit st: state.as_mut_slice(), edit store: store.as_mut_slice()", "")
    elif suite=="transport":
        tags = {20,21,22,23,24,25}
        compare = dict(operations=sum(int(x.split()[0]) in tags for x in (here/"vectors.txt").read_text().splitlines()))
        tests = (here/"transport_edges.lsrk").read_text()
        names = ["dispatch", "dispatch_boundary","transport_limits","early_completion",
                 "malformed_count_and_empty_url","abort_storage","retire_distinct_slots"]
        tests += bodies["ah_effects_launch"]
        tests += bodies["ah_effects_queue"].replace(
            "if ah_http_start(edit st: state.as_mut_slice(),ticket: key)!=answer:",
            "if ah_http_begin(edit st: state.as_mut_slice(),ticket: key,wrapping: false,edit reply: ids.as_mut_slice())!=1 or ids[0]!=answer:")
        tests += "".join(bodies["test_ah_effects_"+n] for n in names)
        driver = (common.ROOT/"oracle/group.lsrk").read_text().replace("GROUP","effects")
        tests += """fn ah_effects_case(tag: u32,x,want: Slice[u8]) -> bool:
	facets fuel
	if tag>=24: return ah_effects_launch(tag:,x:,want:)
	return ah_effects_queue(tag:,x:,want:)
"""
        tests += driver.replace(", edit st: state.as_mut_slice(), edit store: store.as_mut_slice()", "")
    elif suite=="fragments":
        tags = {11,12}
        compare = dict(operations=sum(int(x.split()[0]) in tags for x in (here/"vectors.txt").read_text().splitlines()))
        tests = (here/"fragment_edges.lsrk").read_text()
        driver = (common.ROOT/"oracle/group.lsrk").read_text().replace("GROUP","effects")
        tests += driver.replace(", edit st: state.as_mut_slice(), edit store: store.as_mut_slice()", "")
    else:
        raise ValueError(suite)
    for line in (here/"vectors.txt").read_text().splitlines():
        tag,a,b=line.split()
        if int(tag) in tags:
            x,y=common.unhex(a),common.unhex(b)
            raw.extend(struct.pack("<3I",int(tag),len(x),len(y))+x+y)
    assert raw
    tests = common.literal("TRACES",raw) + tests
    prefix, imported = dependencies(program,subject,tests)
    (folder/"prefix.inc").write_text(prefix)
    (folder/"tests.inc").write_text(tests)
    replay = trial(subject,folder,mode,[work/name for name in imported])
    return dict(native=compare, replay=replay)


def main():
    mode, suite=sys.argv[1:3]
    if suite=="contracts":
        return contracts(mode)
    sys.path.insert(0,str(here.parents[1]/"oracle"))
    import combined
    work = Path(os.environ["TMPDIR"])
    folder=work/"focus"
    folder.mkdir(exist_ok=True)
    combined.joined(folder, ["effects"])
    return focused(suite, (folder/"hybrid.lsrk").read_text(), work, mode)


if __name__ == "__main__":
    print(json.dumps(main(), indent=2))
