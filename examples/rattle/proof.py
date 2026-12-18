"""Local naming experiment. Nothing here feeds a verdict back into Laser."""
from build import CARRY, DECODE, ROOT, HERE, LASER, Path, build, digest, json, once, os, subprocess, sys
import re
from time import monotonic_ns

# @ref LLP 0050.001.006#an-edit-matrix-with-a-real-refusal
CLIENT = """
namespace Laser.Machine
def low (m : Word) (p : Program) : Prop :=
  match portable p, machine p with
  | some k, some a => ∀ w : Nat → Word,
    ((k.map (eval w)).headD 0 ^^^ m) = (a.map (eval w)).headD 0
  | _, _ => False

theorem zeroMask (p : Program) (h : claim p) : low 0 p := by
  unfold low
  unfold claim at h
  cases hp : portable p <;> cases hm : machine p <;> simp only [hp, hm] at h ⊢ <;> try contradiction
  all_goals intros w; rw [h w]; simp

example : low MASK packet0 := zeroMask packet0 result0
end Laser.Machine
"""


def timed(w, name, args, reject=False):
    env = dict(os.environ, ELAN_TOOLCHAIN=(ROOT/"lean/LaserCheck/lean-toolchain").read_text().strip(),
               LEAN_PATH=str(w))
    start = monotonic_ns()
    r = subprocess.run(args, cwd=w, capture_output=True, text=True, env=env)
    elapsed = (monotonic_ns()-start)/1e6
    output = r.stdout + r.stderr
    (w/(name+".log")).write_text(output)
    if reject:
        if not r.returncode or "type mismatch" not in output.lower() or not re.search("low (1|requestedMask) packet0", output):
            raise ValueError(output[:800])
    elif r.returncode:
        raise ValueError(output[:800])
    print("ms", name, round(elapsed, 1), "refused" if reject else "ok", flush=True)


def local(script):
    base, body = script.split("-- Source BLAKE3 ")
    key, rest = body.split("\n", 1)
    [declaration] = re.findall(r"theorem (result0_[0-9a-f]{64}) :", rest)
    if rest.count(declaration) != 2:
        raise ValueError("unexpected proof references")
    return base, rest.replace(declaration, "result0"), (key, declaration)


def identity(w):
    # Minimal drift detector for the fixture. Does not authenticate the
    # compiler or the import closure and cannot authorize a cache hit.
    return tuple(digest(p.read_bytes()) for p in
                 (w/"Model.lean",w/"Model.olean",ROOT/"lean/LaserCheck/lean-toolchain"))


def trial(w):
    w.mkdir()
    lean = ["lean", "-DwarningAsError=true"]
    timed(w, "version", [LASER,"--version"])
    timed(w, "split", [*lean, HERE/"Split.lean"])
    for name, source in [
        ("base", CARRY),
        ("rename", CARRY.replace("incomingRow", "renamedRow")),
        ("caller", once(CARRY,"afterRow[0]=row.a","afterRow[0]=row.w")),
        ("wire", DECODE),
        ("local", DECODE.replace("pcs", "targets").replace("decode_targets", "decode_pcs")),
        ("status", once(DECODE, "const FULL: u8=4","const FULL: u8=5")),
    ]:
        machine = name in ("base","rename","caller")
        module = "carry" if machine else "decode"
        flags = ["--prove-asm"] if machine else ["--lean"]
        out = build(w,name,source,module,flags,prefix=False)
        r = json.loads((out.parent/"build.json").read_text())
        print(name, "build_ms", r["elapsed_ms"], "proof_ms", r.get("proof_ms","na"),
              "ir", r.get("ir_blake3", r.get("ir_hash")), "archive", digest((out/"lib.a").read_bytes()))
        timed(w, name+"_clang", ["clang","-O3","-c",out/(module+".c"),"-o","probe.o"])
        timed(w, name+"_link", ["clang","-dynamiclib","probe.o","-o","probe.dylib"])
        if not machine:
            continue
        timed(w, name+"_witness", [os.environ["LASER_LEAN_CHECK"],out/"portable.lsrw"])
        model, statement, mapping = local((out/"selection.lean").read_text())
        if name=="base":
            original = model, statement, mapping
            (w/"Model.lean").write_text(model)
            timed(w, "prepare", [*lean,"-o","Model.olean","Model.lean"])
        elif original[:2] != (model,statement) or original[2] == mapping:
            raise ValueError("review the new declaration and context")
        (w/(name+".json")).write_text(json.dumps(mapping))
        print("provenance", name, *mapping, "local", digest(statement.encode()))
        (w/"Local.lean").write_text("import Model\n"+statement)
        timed(w,name+"_import",[*lean,"Local.lean"])
    for label, prefix in [("fresh",model),("warm","import Model\n")]:
        for mask in ("0","1"):
            (w/"Client.lean").write_text(prefix+statement+CLIENT.replace("MASK",mask))
            timed(w,label+mask,[*lean,"Client.lean"],mask=="1")


    # Rebuild the import after changing a dependency without changing the client.
    fixed = "import Model\n"+statement+CLIENT.replace("MASK","requestedMask")
    (w/"Client.lean").write_text(fixed)
    for mask in ("0","1"):
        definition = f"\nnamespace Laser.Machine\ndef requestedMask : Word := {mask}\nend Laser.Machine\n"
        (w/"Model.lean").write_text(model+definition)
        if mask=="1":
            # Negative control. Lean consumes the compiled module even if
            # the source has changed. This success is not an accepted build.
            timed(w,"stale_direct",[*lean,"Client.lean"])
            if identity(w) == receipt:
                raise ValueError("accepted stale object")
            print("stale import refused before reuse")
        timed(w,"dependency"+mask,[*lean,"-o","Model.olean","Model.lean"])
        receipt = identity(w)
        timed(w,"dependent"+mask,[*lean,"Client.lean"],mask=="1")


if __name__ == "__main__":
    trial(Path(sys.argv[1]).resolve())
