"""Replay the equations in a fresh directory after measure.py ibex."""
# @ref LLP 0049.017.010.001#revision-for-storage-identity
import json
import subprocess
from pathlib import Path
import shutil
from check import AXIOMS, LASER, LEAN, compile_lean, require, run

HERE = Path(__file__).resolve().parent
DECODER = ["decode.decode_pcs", "observe.last_pc", "decode.advancing_last", "observe.retry"]
STAGE = ["plate.stage", "show.first"]


def query(app, names):
    return run(LASER, "query", "edit", app, *names, "--proof-input")


def renamed(q, tag):
    start = "import LaserCheck.EditProduct\nnamespace Quoted\n"
    require(q.startswith(start) and q.endswith("end Quoted\n"), "unexpected question format")
    return q.removeprefix("import LaserCheck.EditProduct\n").replace(" Quoted\n", " "+tag+"\n")


def replace(src, old, new):
    require(src.count(old) == 1, "edit no longer unique: "+old)
    return src.replace(old, new)


def controls(w, trial):
    # Re-run the K frontend on every change. Never mutate proof terms.
    data = (trial/"decode.lsrk").read_text()
    app = (trial/"observe.lsrk").read_text()
    saved = "  let saved=as_u64(pcs[second.count-1])\n"
    again = "  let again=decode_pcs(c, edit pcs: pcs)\n"
    q = "import LaserCheck.EditProduct\n"
    for tag, provider, caller in [
        ("Delayed", data, replace(app, saved+again, again+saved)),
        ("Wrong", data, replace(app, "decode_pcs(b,", "decode_pcs(a,")),
        ("Store", replace(data, "pcs[i]=pc\n    saved=as_u64(pc)\n    pc=pc+%n",
                          "pcs[i]=0\n    saved=as_u64(pc)\n    pc=pc+%n"), app),
        ("Table", replace(data, r"\x02\x00\x01\x01\x03\x02", r"\x01\x00\x01\x01\x03\x02"), app),
    ]:
        (w/"decode.lsrk").write_text(provider)
        (w/"observe.lsrk").write_text(caller)
        q += renamed(query(w/"observe.lsrk", DECODER),tag)
    shutil.copy(HERE/"plate.lsrk", w)
    src = (HERE/"show.lsrk").read_text()
    for tag, caller in [("Dropped", replace(src, "result.status==0 and ", "")),
                        ("Written", src.replace("result.count","result.written"))]:
        (w/"show.lsrk").write_text(caller)
        q += renamed(query(w/"show.lsrk", STAGE),tag)
    targets = ["logic.guarded", "logic.forced", "logic.twice", "logic.shifted"]
    logic = HERE/"logic.lsrk"
    q += renamed(query(logic, targets), "Logic")
    good = json.loads(run(LASER, "test", logic, "--json"))
    require(good["ok"] and good["passed"] == 2, good)
    forced = w/"logic.lsrk"
    forced.write_text(replace(logic.read_text(), "return guarded(", "return forced("))
    case = subprocess.run([LASER, "test", forced, "--json"], capture_output=True,
                          text=True, timeout=120)
    fail = json.loads(case.stdout)["failures"][0]
    require(case.returncode == 1 and "Trap(Overflow" in fail["pilot"] and
            fail["native-o3_status"] == "LASER_TRAP_OVERFLOW" and
            fail["native-asan-ubsan_status"] == "LASER_TRAP_OVERFLOW", fail)
    forced.write_text(replace(logic.read_text(), "pcs[0]=code.len", "pcs[0]=1"))
    q += renamed(query(forced, targets), "Overwritten")
    (w/"Changes.lean").write_text(q)


def replay(w, trial):
    w.mkdir()
    (w/"LaserCheck").mkdir()
    for model in ["RegionCredits", "EditOutcome", "EditClient", "EditProduct"]:
        shutil.copy(LEAN/"LaserCheck"/(model+".lean"), w/"LaserCheck")
        compile_lean(w, "LaserCheck/"+model)
    (w/"Question.lean").write_text(query(trial/"observe.lsrk", DECODER))
    compile_lean(w, "Question")
    raw = (trial/"layout.bin").read_bytes()
    require(len(raw) == 512, "expected Rust layout.bin")
    (w/"Widths.lean").write_text("import Question\nnamespace PCs\n"
        + "def layout : Array Nat := ("+str(list(raw))+").toArray\nend PCs\n")
    compile_lean(w, "Widths")
    (w/"Stage.lean").write_text("import LaserCheck.EditProduct\n"+renamed(
        query(HERE/"show.lsrk", STAGE), "Stage"))
    compile_lean(w, "Stage")
    controls(w, trial)
    compile_lean(w, "Changes")
    for name, claims in [
        ("Cursor", "lookup total"), ("Decoder", "provider frame"), ("Fused", "fused"),
        ("Observe", "observer agreement"), ("Retry", "repeated"),
        ("Contract", "decoderAdmits stageAdmits sizes preserve reuse"),
        ("Memory", "memoryRetry"), ("Examples", ""),
    ]:
        shutil.copy(HERE/(name+".lean"), w)
        compile_lean(w, name, {"PCs."+c:AXIOMS for c in claims.split()})
