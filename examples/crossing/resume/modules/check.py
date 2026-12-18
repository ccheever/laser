"""Rebuild in an empty directory. Requires the sibling check.py control run."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
BASE = HERE.parent
LEAN = BASE.parents[2] / "lean/LaserCheck"
LASER = Path(os.environ["LASER"]).resolve()
AXIOMS = "[propext, Classical.choice, Quot.sound]"


def require(ok, msg):
    if not ok:
        raise ValueError(msg)


def run(*args, fail=None):
    p = subprocess.run(args, capture_output=True, text=True, timeout=120)
    if fail:
        require(p.returncode == 1 and fail in p.stderr and not p.stdout, p)
    else:
        require(p.returncode == 0, p)
    return p.stdout


def compile_lean(w, name, claim=None, rejection=None):
    start = time.monotonic()
    paths = [w, w.parent/"isolated"]
    env = dict(os.environ, ELAN_TOOLCHAIN=(LEAN/"lean-toolchain").read_text().strip(),
               LEAN_PATH=os.pathsep.join(map(str, paths)))
    src = w/(name+".lean")
    p = subprocess.run(["lean", "-j2", "-M2048", "-DwarningAsError=true", "-o",
                        name+".olean", name+".lean"], cwd=w, env=env,
                       capture_output=True, text=True, timeout=120)
    log = p.stdout+p.stderr
    src.with_suffix(".log").write_text(log)
    print(w.name, name, round(time.monotonic()-start, 3), flush=True)
    if rejection:
        diagnostic = {"Pin": "decide", "Probe": "tactic `rfl` failed"}.get(name,"type mismatch")
        require(p.returncode == 1 and rejection in log and diagnostic in log.lower(), log[:600])
    else:
        claims = claim if isinstance(claim, dict) else ({claim: AXIOMS} if claim else {})
        lines = [f"'{name}' depends on axioms: {deps}" for name,deps in claims.items()]
        require(p.returncode == 0 and log.splitlines() == lines, log[:600])


# @ref LLP 0049.017.010.000#use-the-existing-open-program
def quotation(q):
    # Only export the existing loop-free open client. Recheck the real
    # open and closed definitions in Bind for every provider and edit.
    def section(first, stop):
        require(q.count("\n"+first)==1 and q.count("\n"+stop)==1, first)
        return q[q.index("\n"+first):q.index("\n"+stop)]
    return ("import LaserCheck.EditClient\nnamespace Quoted\nopen Laser.Edit\n"
            + section("abbrev Operation :=", "def sites0 ")
            + section("def open1 ", "def client1Code ") + "\nend Quoted\n")


def isolate(w, q):
    w.mkdir()
    # No provider, generated question or other project artifacts on LEAN_PATH.
    (w/"LaserCheck").mkdir()
    for model in ["RegionCredits","EditOutcome","EditClient"]:
        shutil.copy(LEAN/"LaserCheck"/(model+".lean"),w/"LaserCheck")
        compile_lean(w,"LaserCheck/"+model)
    # Only change the source of the shared interpreter definitions.
    prefix = (BASE/"Prefix.lean").read_text()
    require(prefix.startswith("import Question\n"), "Prefix imports changed")
    (w/"Prefix.lean").write_text(prefix.replace("import Question", "import LaserCheck.EditClient", 1))
    compile_lean(w, "Prefix")
    (w/"Quoted.lean").write_text(quotation(q))
    compile_lean(w, "Quoted")
    for name in ["Consumer", "Falsify"]:
        shutil.copy(HERE/(name+".lean"), w)
        compile_lean(w, name, "ImportLaw.consumer" if name == "Consumer" else None)
    require([l for l in (w/"Consumer.lean").read_text().splitlines()
             if l.startswith("import ")] == ["import Prefix", "import Quoted"], "consumer imports")


def snapshot(w):
    return {p.name: (p.stat().st_mtime_ns, hashlib.sha256(p.read_bytes()).hexdigest())
            for p in w.rglob("*.olean")}


def sources(w, schedule, config="one", rename=False):
    w.mkdir()
    graph = (BASE/(config+".lsrm")).read_text()
    worker = (HERE/"worker.lsrk").read_text()
    if config == "two":
        worker = worker.replace("dst[i]=value", "dst[i]=value+%value")
    if rename:
        graph = graph.replace("advance", "renamed")
        worker = ("pub fn unrelated(n: u32) -> u32:\n\tfacets no_gc, fuel\n\treturn n\n\n"
                  + worker.replace("advance", "renamed"))
    (w/"code.lsrm").write_text(graph)
    (w/"worker.lsrk").write_text(worker)
    shutil.copy(HERE/("provider.lsrk" if schedule == "A" else "single.lsrk"), w/"provider.lsrk")
    shutil.copy(HERE/"app.lsrk", w)
    local = "\n".join((w/(m+".lsrk")).read_text() for m in ["worker","provider","app"])
    (w/"local.lsrk").write_text(re.sub(r'^from .*$', '', local, flags=re.M))


def project(w, provider="provider", fail=None):
    return run(LASER, "query", "region", w/"app.lsrk", w/"code.lsrm",
               "--value-input", "--caller", "worker.checked", "--project-clients",
               provider+".split,app.last", fail=fail)


def closed(q):
    return [re.search(r"^def "+d+r" .*?(?=^def |^abbrev |^end )", q, re.M | re.S)[0].strip()
            for d in ["portable", "trial", "caller", "client0Code", "client0", "client1Code", "client1"]]


def prove(w, c, schedule, config, rename=False):
    sources(w, schedule, config, rename)
    q = project(w)
    flat = run(LASER, "query", "region", w/"local.lsrk", w/"code.lsrm", "--value-input",
               "--caller", "checked", "--clients", "split,last")
    require(closed(q) == closed(flat), "changed closed question")
    data = (c/"image").read_bytes()
    words = [int.from_bytes(data[i:i+4], "little") for i in range(0,len(data),4)]
    (w/"Question.lean").write_text(q+f"\ntheorem image : Direct.trial.words = {words} := by decide +kernel\n")
    shutil.copy(BASE/"cfg"/(config+".lean"), w/"Config.lean")
    shutil.copy(HERE/("TwoCalls.lean" if schedule == "A" else "OneCall.lean"), w/"Plan.lean")
    names = ["Question","Worker","Config","Arm","Guard","Bind"]
    for name in names + (["Clients"] if schedule == "A" else []) + ["Plan","Application"]:
        if name in ("Bind","Application"):
            shutil.copy(HERE/(name+".lean"), w)
        elif name in ("Worker","Arm","Guard","Clients"):
            shutil.copy(BASE/(name+".lean"), w)
        compile_lean(w, name, {"Bind":"Binding.observer","Application":"Binding.application"}.get(name))
    shutil.copy(HERE/"Copy.lean",w)
    if config == "two":
        compile_lean(w,"Copy",rejection="supplies copy")
    else:
        compile_lean(w,"Copy","Binding.requiredCopy")
    # Hold the original words fixed even after a successful semantic proof.
    pin = (c.parent/"one/image").read_bytes()
    expected = [int.from_bytes(pin[i:i+4],"little") for i in range(0,len(pin),4)]
    (w/"Pin.lean").write_text("import Question\n"+
        f"example : Direct.trial.words = {expected} := by decide +kernel\n")
    if config == "one":
        compile_lean(w,"Pin")
    else:
        compile_lean(w,"Pin",rejection="is false")
    # This direct machine replay is on the flattened control only.
    leaf = run(c.parent/"digest", c/"image").strip()
    for entry in ["checked", "split", "last"]:
        j = json.loads(run(LASER, "test-region", w/"local.lsrk", w/"code.lsrm",
                           "--replay", c/entry, "--exact-body", "--caller", entry, "--json"))
        (w/(entry+".json")).write_text(json.dumps(j))
        n = len((c/entry).read_text().splitlines())
        require(j["passed"] and j["cases"] == j["expected_cases"] == n > 0 and
                j["region_calls"] > 0 and j["direct_site_checked"] and j["caller"] == entry
                and j["direct_leaf_blake3"] == leaf and j["test_only"]
                and not j["selectable"] and not j["proved"], j)
        print(w.name, entry, n, j["region_calls"], flush=True)
    return q, leaf


def mutations(root, control):
    # Recompile the actual binding, never import the positive Question.
    for label, module, before, after in [
        ("retarget","app","provider.lsrk","twin.lsrk"),
        ("cut","app","let n=split(src:, edit dst:, cut:)",
         "let z:u32=0\n\tlet n=split(src:, edit dst:, cut:z)"),
        ("extra","app","let n=split","let unused=split(src:, edit dst:, cut:)\n\tlet n=split"),
        ("continue","app","dst[n-1]","dst[0]"),
        ("first","provider",".tail",".take"),
        ("stop","provider","left!=0","left==0"),
    ]:
        w = root/label
        sources(w,"A")
        p = w/(module+".lsrk")
        require(before in p.read_text(), label)
        p.write_text(p.read_text().replace(before,after))
        if label == "retarget":
            shutil.copy(w/"provider.lsrk", w/"twin.lsrk")
            project(w, fail="missing module provider")
            changed = project(w, "twin")
            require(closed(control) == closed(changed), "retarget changed semantics")
        else:
            changed = project(w)
        require(control != changed, label)
        (w/"Question.lean").write_text(changed)
        compile_lean(w,"Question")
        shutil.copy(HERE/"Bind.lean",w)
        if module == "app":
            compile_lean(w,"Bind",rejection="Direct.sites1" if label=="retarget" else "Direct.open1")
        else:
            compile_lean(w,"Bind","Binding.observer")
            # Check the schedule itself before any provider semantics.
            source = (HERE/"TwoCalls.lean").read_text().replace("import Clients","")
            (w/"Shape.lean").write_text(source.split("theorem provider ")[0]+"\nend Binding\n")
            compile_lean(w,"Shape",rejection="Direct.client0Code")
    # Swap only an abstract hook. Every closed command and site still agrees.
    w = root/"ordinal"
    w.mkdir()
    changed = control.replace("(_hooks 1)","(_hooks 0)",1)
    require(control != changed and closed(control)==closed(changed),"hook mutation")
    (w/"Question.lean").write_text(changed)
    compile_lean(w,"Question")
    shutil.copy(HERE/"Bind.lean",w)
    compile_lean(w,"Bind","Binding.observer")
    shape = (HERE/"TwoCalls.lean").read_text().replace("import Clients","")
    (w/"Shape.lean").write_text(shape.split("theorem provider ")[0]+"\nend Binding\n")
    compile_lean(w,"Shape",rejection="Direct.open0")
    print("Rejected six stale bindings and a changed open hook", flush=True)


# @ref LLP 0049.017.010.000#decision-test
def edits(root):
    for name, guard, body in [
        ("equivalent", "if n<1: return 4294967299", None),
        ("missing", "", """
def zero : Heap := fun _ => 0
def noneCopied : Operation := fun _ _ h => some (.done ⟨0,h⟩)
-- Nonempty source with a zero first element. The actual copy law
-- supplies zero committed words. Subtracting one then fails.
example : count copy s d 2 zero = ⟨0,zero⟩ := by rfl
example : (observe copy s d 2 zero).status = 4294967299 := by rfl
example : K.seq (Direct.open1 (fun _ _ => none) (fun _ => noneCopied) 0)
    (start s d 2 zero) = none := by rfl
"""),
        ("twice", "let m=split(src:, edit dst:, cut:)\n\tif m==0: return 4294967299\n\tif n==0: return 4294967299", """
def onSite (i : Nat) : Operation := fun fuel _ before =>
  if fuel != 41 then none else
  if i = 0 then some (.done ⟨1,fun _ => 7⟩)
  else if i = 1 && before 4 == 7 then some (.done ⟨2,fun p => if p = 4 then 19 else 21⟩)
  else none
def resultAt (f : Nat → Operation) : Option Nat := do
  let .done a ← K.seq (Direct.open1 (fun _ _ => none) f 41) (start s d 2 h) | none
  return a.status
-- Vary abstract returns independently. Observe position zero from
-- the first count, in the second post-state. These are route probes.
example : resultAt onSite = some 19 := by rfl
example : resultAt (fun _ => onSite 0) = some 7 := by rfl
example : resultAt (fun _ => onSite 1) = none := by rfl
example : Direct.sites1.map (·.dst) = [3,5] := by rfl
example : ∀ (svc : Service Direct.trial Direct.caller) n,
    Direct.client1Code svc.invoke n =
      Direct.open1 (fun _ => svc.invoke) (fun _ => Direct.client0.apply svc) n := by
  intros
  rfl
""")]:
        w = root/name
        sources(w, "A")
        app = w/"app.lsrk"
        app.write_text(app.read_text().replace("if n==0: return 4294967299",guard))
        question = project(w)
        (w/"Question.lean").write_text(question)
        compile_lean(w, "Question")
        if body is None:
            (w/"Quoted.lean").write_text(quotation(question))
            compile_lean(w,"Quoted")
            shutil.copy(HERE/"Consumer.lean",w)
            compile_lean(w,"Consumer","ImportLaw.consumer")
            shutil.copy(HERE/"Bind.lean",w)
            compile_lean(w,"Bind","Binding.observer")
        else:
            (w/"Test.lean").write_text("import Question\nimport Falsify\n"
                "open Laser.Edit Laser.Edit.Prefix ImportLaw Controls\n"+body)
            compile_lean(w,"Test")


def second_target(root):
    # Replace just the second use with an identical provider under a
    # different name. Its placement and the first use are unchanged.
    w = root/"twin"
    sources(w,"A")
    twin = (w/"provider.lsrk").read_text().replace("pub fn split(", "pub fn other(")
    (w/"twin.lsrk").write_text(twin)
    src = (root/"twice/app.lsrk").read_text().replace("let m=split(", "let m=other(")
    (w/"app.lsrk").write_text('from "twin.lsrk" import other\n'+src)
    q = run(LASER, "query", "region", w/"app.lsrk", w/"code.lsrm",
            "--value-input", "--caller", "worker.checked", "--project-clients",
            "provider.split,twin.other,app.last")
    (w/"Question.lean").write_text(q)
    compile_lean(w,"Question")
    (w/"Twin.lean").write_text("""import Question
open Laser.Edit Direct
def key (s : String) := s.toUTF8.data.toList.map UInt8.toNat
def site (m f : String) (d : Nat) : Site :=
  ⟨key "app",key "last",key m,key f,d,[.read 0,.edit 1,.scalar 2]⟩
example : sites2 = [site "provider" "split" 3, site "twin" "other" 5] := by rfl
example : sites2 ≠ [site "provider" "split" 3, site "provider" "split" 5] := by
  intro h
  have bad := congrArg (fun ss => ss.map (·.targetModule)) h
  exact (by decide : [key "provider",key "twin"] ≠ [key "provider",key "provider"]) bad
example (svc : Service trial caller) (n : Nat) :
    client2Code svc.invoke n =
      open2 (fun _ => svc.invoke) (fun i => if i = 0 then client0.apply svc
        else client1.apply svc) n := by rfl
example (h : K.Hook) (n : Nat) : client0Code h n = client1Code h n := by rfl
""")
    compile_lean(w,"Twin")
    # Equal implementations would hide a swapped hook in the closed theorem.
    # Repeat the actual two-site probe with distinguishable operations.
    probe = (root/"twice/Test.lean").read_text().split("example : ∀")[0]
    probe = probe.replace("Direct.open1", "Direct.open2").replace("Direct.sites1","Direct.sites2")
    (w/"Probe.lean").write_text(probe)
    compile_lean(w,"Probe")
    stale = root/"hook2"
    stale.mkdir()
    require(q.count("(_imports 1)")==1,"ambiguous second import")
    (stale/"Question.lean").write_text(q.replace("(_imports 1)","(_imports 0)"))
    compile_lean(stale,"Question")
    (stale/"Probe.lean").write_text(probe)
    compile_lean(stale,"Probe",rejection="resultAt onSite")


def main(root, control):
    root.mkdir()
    iso = root/"isolated"
    # Conditional law only. It imports neither the decoder nor the consumer.
    shutil.copy(HERE/"Publish.lean",root)
    compile_lean(root, "Publish", {
        "Publish.currentRead": "[propext]",
        "Publish.republished": "[propext, Quot.sound]",
        "Publish.inhabited": "[propext, Quot.sound]",
        "Publish.advance": "[propext, Quot.sound]",
        "Publish.authorized": "[propext]",
        "Publish.disjoint": AXIOMS,
        "Publish.retry": "[propext, Quot.sound]",
        "Publish.stale": "[propext]",
    })
    sources(root/'source','A')
    isolate(iso, project(root/'source'))
    stamp = snapshot(iso)
    print("Isolated",stamp,flush=True)
    for schedule in ["A","B"]:
        first, pin = prove(root/(schedule+"one"),control/"one",schedule,"one")
        for config in ["rebound","two"]:
            _, leaf = prove(root/(schedule+config),control/config,schedule,config)
            require(leaf != pin, "unexpected match to original physical demand")
        again, leaf = prove(root/(schedule+"rename"),control/"one",schedule,"one",True)
        require(leaf == pin and closed(first) == closed(again) and first != again,
                "rename must change declaration IDs, not the leaf or closed body")
    mutations(root,project(root/"Aone"))
    edits(root)
    second_target(root)
    require(stamp == snapshot(iso), "consumer was rebuilt")
    print("Same consumer artifact across both schedules and all placements")


if __name__ == "__main__":
    main(*[Path(a).resolve() for a in sys.argv[1:]])
