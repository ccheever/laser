"""Verify per-file kmutate receipts against regenerated, fixed-answer suites."""
import json
import re
import sys
from assemble import here, scratch
from refusals import digest, environment

ledger = here/"sample-inputs.json"


def records(key):
    group = key.split("/")[0]
    table = here if group in {"core","flow"} else here/group
    prefix = (key+".lsrk\t").encode()
    return [r for r in (table/"mutation-sample.tsv").read_bytes().splitlines(keepends=True)
            if r.startswith(prefix)]


def commands(key):
    paths = ["oracle/mutate.py","oracle/fast_replay.py"]
    if key.startswith("shared/"):
        paths.append("oracle/shared_mutate.py")
    return {p:digest((here/p).read_bytes()) for p in paths}


def inputs(key, tmp):
    from mutate import targets
    # Old samples retain their original row labels. Both query suites now
    # run in the lead scratch directory and require no flow sources.
    if key in {"flow/inline", "flow/edges"}:
        key = key.replace("flow/", "core/")
    group, name = key.split("/")
    files = {"source": digest((here/(key+".lsrk")).read_bytes())}
    if group == "shared":
        todo = [name+"_test.lsrk"]
        while todo:
            unit = todo.pop()
            if unit in files:
                continue
            path = {"shared.lsrk":here/"shared.lsrk", "ends.lsrk":here/"paint/ends.lsrk"}.get(
                unit, here/"shared"/unit)
            files[unit] = digest(path.read_bytes())
            todo.extend(re.findall(r'^from "([^"]+)" import ', path.read_text(), re.M))
    else:
        entry = targets[key]
        folder = tmp if group=="core" else tmp/group
        if isinstance(entry, tuple):
            module, _, harness = entry
            files[harness] = digest((here/harness).read_bytes())
            files["binding"] = digest((folder/module/(module+".rs")).read_bytes())
            for path in sorted(folder.glob("*.bin")):
                files[path.name] = digest(path.read_bytes())
        else:
            module = entry
        # The joined test unit embeds the recorded answer bytes and all K imports.
        files["suite"] = digest((folder/(module+".lsrk")).read_bytes())
        if key in {"core/inline","core/edges"}:
            files["vectors"] = digest((folder/(name+".bin")).read_bytes())
    return files


def result(rows):
    assert 0 < len(rows) <= 40 and all(b"\trefused\t" in r or b"\tSURVIVED\t" in r for r in rows)
    return dict(sample=digest(b"".join(rows)), faults=len(rows))


def legacy(tmp):
    # The original launcher hash is historical. Its complete per-copy probe
    # is byte-identical to the one that made the 12 inline observations.
    source = (here/"oracle/mutate.py").read_text()
    probe = source[source.index("def probe():"):source.index("def launch(")].strip()
    rows = records("flow/inline")
    assert len(rows)==12 and all(b"\trefused\t" in r for r in rows)
    return dict(**inputs("flow/inline", tmp), **result(rows),
                probe=digest(probe.encode()))


def current(key, tmp, env):
    book = json.loads(ledger.read_text())
    # A path move alone must neither launch another sweep nor make a
    # later replacement sample compete with its predecessor.
    if key in {"core/inline", "core/edges"} and key not in book.get("sweeps", {}):
        key = key.replace("core/", "flow/")
    if key=="flow/inline" and "inline" in book:
        original = dict(book["inline"])
        # The old unit prefixed 466567 bytes of unrelated dependencies.
        # Verify the retained suffix, including every test and answer byte.
        original["suite"] = book["retained_inline"]["suite"]
        return book["inputs"]==env and original==legacy(tmp)
    row = book.get("sweeps",{}).get(key)
    if not row:
        return False
    scripts = commands(key)
    if key == "flow/edges":
        # Map the two renamed launch targets back to the recorded paths.
        path = "oracle/mutate.py"
        assert scripts[path] == book["relocated_launcher"]
        old = (here / path).read_bytes().replace(b'"core/edges":', b'"flow/edges":')
        scripts[path] = digest(old.replace(b'"core/inline":', b'"flow/inline":'))
    return row == dict(inputs=env, files=inputs(key,tmp), scripts=scripts, **result(records(key)))


def record(key, tmp, env):
    folder = tmp/"fault_checks"/key
    row = json.loads((folder/"checked.json").read_text())
    group = key.split("/")[0]
    raw = (folder/"results.tsv").read_text().splitlines()[1:]
    lines = [(group+"/"+"\t".join(r.split("\t")[:7])+"\n").encode() for r in raw]
    assert lines == records(key) and all(line.startswith((key+".lsrk\t").encode()) for line in lines)
    assert row == dict(inputs=env, files=inputs(key,tmp), scripts=commands(key), **result(lines))
    book = json.loads(ledger.read_text())
    if key == "core/inline":
        book.pop("inline", None)
        book.pop("retained_inline", None)
    if key == "core/edges":
        book["sweeps"].pop("flow/edges", None)
        book.pop("relocated_launcher", None)
    book.setdefault("sweeps",{})[key]=row
    ledger.write_text(json.dumps(book, indent=2)+"\n")


def validate(env, tmp):
    book = json.loads(ledger.read_text())
    keys = (["flow/inline"] if "inline" in book else []) + sorted(book.get("sweeps",{}))
    for key in keys:
        if not current(key, tmp, env):
            raise SystemExit(f"Stale sample for {key}. Check changed inputs before recording a new sweep.")
        print("Verified",key,"sample",len(records(key)))


if __name__ == "__main__":
    from run import compiler_pin, rust_pin
    env = environment(compiler_pin(), rust_pin, here)
    if sys.argv[1:]:
        if len(sys.argv)!=3 or sys.argv[1]!="--record":
            sys.exit("usage: sample_check.py [--record GROUP/FILE]")
        record(sys.argv[2], scratch, env)
    else:
        validate(env, scratch)
