"""Closed native session using the same Unicode writers as portable replay."""
from assemble import here, scratch
import json
import os
import re


def source(engine):
    private = re.sub(r"^@export_abi\n", "", engine, flags=re.M)
    return private.replace("pub fn ", "fn ") + "\n" + (here / "core/scan.lsrk").read_text()


def build(run, engine):
    unit = source(engine) + "\n" + (here / "core/scan_owner.lsrk").read_text()
    (scratch / "scan.lsrk").write_text(unit)
    result = json.loads(run(os.environ["LASER"], "build", "scan.lsrk", "--owner", "TeScanOwner",
                            "--release", "--lean", "--emit-abi", "scan", "--static-lib",
                            "libscan.a", "--json"))
    assert not result["paged"] and result["verification_mode"] == "lean4"
    info = result["lean_ir"]
    return dict(approved=info["approved"], residual=info["total"]-info["approved"])


def binding(run):
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "native/engine.c", "-o", "windows.o")
    run("rustc", "--edition=2021", "-O", "--crate-type=rlib", "--crate-name", "engine_k",
        "native/engine.rs", "-o", "libwindows.rlib")
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=scan",
        "--cfg", "windows_test", "--extern", "engine_k=libwindows.rlib", "-C", "link-arg=windows.o",
        here / "oracle/scan.rs", "-o", "scan_test")
    return json.loads(run("./scan_test"))


def cases(engine, tests):
    assert tests.startswith(engine)
    suffix = tests[len(engine):]
    for old, new in (("te_grapheme_boundaries(", "te_owned_g("),
                     ("te_opportunities(", "te_owned_op("),
                     ("te_linebreak_boundaries(", "te_owned_l(")):
        suffix = suffix.replace(old, new)
    return source(engine) + "\n" + (here / "oracle/scan.lsrk").read_text().split("@export_abi")[0] + suffix


def traces(engine, counts, literal):
    unit = source(engine) + "\n" + (here / "oracle/scan_traces.lsrk").read_text()
    for name, mode in (("schedule", 1), ("tokens", 4)):
        data = literal((scratch / (name+".bin")).read_bytes())
        unit += (f"\n@export_abi\nfn test_te_scan_{name}() -> bool:\n\tfacets no_gc, fuel\n"
                 f"\treturn te_scan_traces(data: {data}, mode: {mode}, count: {counts[name]})\n")
    return unit


def mutations():
    return [
        ("scan_mode", "mode==0 or mode>4", "mode==0 or mode>5"),
        ("scan_seed", "and tt_is_scalar(t.cp)", "and t.cp!=0xffffffff"),
        ("scan_flags", "cls>=49 and cls!=63", "cls>49 and cls!=63"),
        ("scan_invalid", "if base_validate(text)!=as_u64(text.len): return false",
         "if base_validate(text)==as_u64(text.len): return false"),
        ("scan_carry", "job.open_word=buffer[count+1]", "job.open_word=0"),
        ("scan_commit", "if result==0: j.phase=2", "if result==1: j.phase=2"),
        ("scan_capacity", "count>limit-rows.len", "count>=limit-rows.len"),
        ("scan_rollback", "while rows.len>saved:", "while rows.len<saved:"),
        ("scan_copy", "dst[i]=rows.at(start+i).value", "dst[i]=rows.at(i).value"),
        ("scan_fence", "if job.phase!=2 or start>rows.len", "if job.phase!=1 or start>rows.len"),
    ]
