"""Link the lead's landed group adapters and audit their combined native calls."""
import csv
import json
import os
import re
import shutil
import tempfile
from pathlib import Path
import sys

flow = Path(__file__).resolve().parents[1]

def inventory_copy():
    # Bidi records physical lines. The lead inventory includes the final
    # empty field. Validate both counts against the actual pinned input
    # before translating the three ledger entries in scratch only.
    tmp = tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"])
    root = Path(tmp.name)/"engine"
    shutil.copytree(flow.parent,root)
    table = root/"bidi/coverage.csv"
    with table.open() as f:
        reader = csv.DictReader(f)
        rows = list(reader)
    changes = {}
    for row in rows:
        path = row["rust_path"]
        text = (Path(os.environ["RUST_TREE"])/path).read_text()
        declared = int(row["rust_lines"])
        fields = len(text.split("\n"))
        if declared != fields:
            assert text.endswith("\n") and declared == fields-1 == len(text.splitlines()), path
            changes[path] = [declared, fields]
            row["rust_lines"] = str(fields)
    if changes:
        with table.open("w") as f:
            writer = csv.DictWriter(f, fieldnames=reader.fieldnames)
            writer.writeheader()
            writer.writerows(rows)
    return tmp, root, changes


copy, engine_root, counts = inventory_copy()
sys.path.insert(0, str(engine_root / "oracle"))
import groups
import runtime_calls
import run as engine
from workspace import prepare, scratch
from integrate import flags_for
from linked import supplemental


def break_probe(run, invoke):
    traces = []
    for name, runner in (("stock",run),("integrated",invoke)):
        workspace = scratch/name
        target = workspace/"text/engine/src/linebreak.rs"
        original = target.read_bytes()
        try:
            target.write_bytes(original+(flow/"oracle/break_probe.rs").read_bytes())
            out = runner("cargo","test","--locked","--offline","-p","exact-text",
                         "--lib","te_record_break_cursor","--","--nocapture",
                         cwd=workspace,env=os.environ)
            trace, = re.findall(r"BREAK_CURSOR (\[[^\n]+\])",out)
            traces.append(json.loads(trace))
        finally:
            target.write_bytes(original)
    assert traces[0]==traces[1] and traces[0]
    return len(traces[0])


def main():
    pin = engine.compiler_pin()
    run = engine.run
    compiler = run(engine.laser, "--version").strip()
    assert "git="+pin in compiler
    rustc = run("rustc", "--version").strip()
    assert rustc.startswith("rustc 1.100.1 ")
    joined = groups.build(run, groups.inventory())
    source = engine.assemble()
    engine.integrated()
    run(engine.laser, "build", "engine.lsrk", "--target=native64", "--lean",
        "--release", "--emit-abi", "native")
    groups.paragraph(run)
    engine.retire.build(run)
    engine.scan.build(run, source)
    stock = prepare("stock")
    suites = engine.integrate(run)
    probe = runtime_calls.extra(run, stock, scratch/"integrated", False)
    def invoke(*args, cwd, env):
        return run(*args, cwd=cwd, env=dict(env, **flags_for(False)))

    probe["flow_values"] = supplemental(scratch/"integrated", invoke)
    probe["break_values"] = break_probe(run,invoke)
    audit = runtime_calls.audit(["core", "flow", *groups.sections()])
    assert engine.compiler_pin() == pin
    result = dict(ok=True, compiler_pin=pin, compiler=compiler, rust_pin=engine.rust_pin,
                  rustc=rustc, bidi_line_counts=counts, joined=joined, suites=suites, probe=probe,
                  native=audit, commands=engine.commands)
    (flow/"joined.json").write_text(json.dumps(result, indent=2)+"\n")
    print(len(audit["successful"]), "native returns")


if __name__ == "__main__":
    main()
