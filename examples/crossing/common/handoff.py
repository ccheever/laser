"""LLP 0049.017.014. Transfer a projected memory history to the two Ibex JSON calls."""
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

from cuts import HERE, audit, audit_probe, section

if not __debug__:
    raise RuntimeError("Assertions are required")

KEYS = ("k_a", "k_b", "matched_a", "matched_b")
# These call addresses, window lengths and VMStamp.Site continuations
# are demands about the original frozen builds, independent of decoding.
SITES = (("first",0x100121e78,17), ("second",0x100122868,18))


# Pin the two full pairs of windows extracted from the archived images.
# This detects a changed fixture. Only capture checks a binary.
PAIRS = {
    "a": "1c506a95b362a60cc29de5dbb41890ffdb3c740d79aa63905dde255c4017c19a",
    "b": "fa4d7ae4ba019303a3b41da95e154e63ccad227b37f92e6e45da511ce755a7e3",
}


def leaf_bytes(key, leaf):
    data = bytes.fromhex(leaf["hex"])
    assert len(data) == (112 if key.startswith("k_") else 100)
    assert len(leaf["bl"]) == len(SITES)
    return data


def capture(root, meta):
    frames = json.loads((HERE/"results/link.json").read_text())
    result = {}
    for key in KEYS:
        exe = root/"vm"/key
        data = exe.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        assert digest == meta[key]["sha256"]
        address,size,offset = section(sp.check_output(["otool","-l",exe],text=True),"__text")
        text = data[offset:offset+size]
        assert size == len(text)

        def interval(pc, n):
            idx = pc-address
            assert pc%4 == 0 and 0 <= idx <= size-n
            return text[idx:idx+n].hex()

        frame = frames[key]
        prologue = [int(w,16) for w in frame["prologue"]]
        assert interval(int(frame["start"],16),32) == struct.pack("<8I",*prologue).hex()
        assert prologue[6:] == [0x910143fd,0xd10a83ff] and frame["distance"] == 752
        # FP = SP + 80, then SP -= 672. Frame at each site is still an assumption.
        leaf = meta[key]["leaf"]
        assert interval(int(leaf["address"],16),len(leaf_bytes(key,leaf))) == leaf["hex"]
        result[key] = dict(image=digest, windows=[interval(pc-24,n*4) for _,pc,n in SITES])
    return result


def validate(meta, original, captures):
    assert set(captures) == set(KEYS)
    for key,record in captures.items():
        leaf_bytes(key,meta[key]["leaf"])
        assert record["image"] == meta[key]["sha256"]
        assert len(record["windows"]) == len(original[key]) == len(SITES)
        digest = hashlib.sha256(bytes.fromhex("".join(record["windows"]))).hexdigest()
        assert digest == PAIRS[key[-1]]
        peer = "k_"+key[-1]
        assert captures[peer]["windows"] == record["windows"]
        assert meta[peer]["leaf"]["address"] == meta[key]["leaf"]["address"]
        for j,(_,pc,n) in enumerate(SITES):
            assert int(meta[key]["leaf"]["bl"][j],16) == pc
            seen = bytes.fromhex(record["windows"][j])
            assert len(seen) == 4*n
            old = original[key][j]
            assert len(old) == (6,11)[j]
            assert seen[20:20+4*len(old)] == struct.pack(f"<{len(old)}I",*[int(w,16) for w in old])


def check_pins(meta, original, captures):
    def refuse(m=meta, o=original, c=captures):
        try:
            validate(m,o,c)
        except AssertionError:
            return
        raise AssertionError("altered evidence accepted")

    for key in KEYS:
        leaf = meta[key]["leaf"]
        for change in (dict(hex=""),dict(hex=leaf["hex"][:-8]),
                       dict(bl=leaf["bl"][:1]),dict(bl=leaf["bl"]*2)):
            refuse(m={**meta,key:dict(meta[key],leaf={**leaf,**change})})
        for j in range(2):
            short = original[key].copy()
            short[j] = short[j][:-1]
            refuse(o={**original,key:short})
    for layout in PAIRS:
        key = "k_"+layout
        for site,idx in ((0,0),(0,-1),(1,0),(1,-1)):
            windows = captures[key]["windows"].copy()
            changed = bytearray.fromhex(windows[site])
            changed[idx] ^= 1
            windows[site] = changed.hex()
            # Alter both peers so equality alone cannot catch the change.
            bad = {k: dict(rec,windows=windows) if k[-1]==key[-1] else rec
                   for k,rec in captures.items()}
            refuse(c=bad)


def proof(name, i, target, window):
    site,pc,n = SITES[i]
    words = struct.unpack(f"<{n}I",bytes.fromhex(window))
    code = [(pc-24+4*k,w) for k,w in enumerate(words)]
    tag = name+"_"+site
    if name.startswith("matched_"):
        peer = "k_"+name[-1]+"_"+site
        return f"""
def code_{tag} : Code := {code}
theorem same_{tag} : code_{tag} = code_{peer} := by rfl
theorem call_{tag} (r other : Regs) (m : Memory) (status value : Word) (layout : Frame r) :
    Delivered .{site} {target} code_{tag} r other m status value := by
  rw [same_{tag}]
  exact call_{peer} r other m status value layout
#print axioms same_{tag}
#print axioms call_{tag}
"""
    return f"""
def code_{tag} : Code := {code}
theorem start_{tag} : Prefix .{site} {target} code_{tag} := by
  intro r other m status value n
  rfl
theorem load_{tag} : CheckedLoad .{site} code_{tag} := by
  intro t l c m
  rfl
theorem use_{tag} : Consumer .{site} code_{tag} := by
  intro a log c m
  rfl
theorem call_{tag} (r other : Regs) (m : Memory) (status value : Word) (layout : Frame r) :
    Delivered .{site} {target} code_{tag} r other m status value :=
  delivery (quoted start_{tag} load_{tag} use_{tag}) r other m status value layout
#print axioms start_{tag}
#print axioms load_{tag}
#print axioms use_{tag}
#print axioms call_{tag}
"""


CONTROLS = """
-- Only proof inputs change. The linked binaries stay untouched.
def baseRegs : Regs := fun
  | 20 => 9 | 22 => 3 | 23 => 3 | 26 => 64 | 29 => 1776 | 31 => 1024 | _ => 11

def replaceAt (code : Code) (idx word : Nat) : Code :=
  code.set idx (code[idx]!.1,word)

def test (i : Site) (code : Code) (status value : Word) (target : Nat := 0x10021e680) := do
  let y ← trace (job i code) (provider target (fun _ => 17) status value)
    {r := baseRegs} (fun _ => 41)
  let .exit pc := y.stop | none
  let access := match y.data with
    | .read a v false :: _ => some (a,v)
    | _ => none
  return (pc,access)

example : Frame baseRegs := by unfold Frame; decide +kernel
example : test .first code_k_a_first 0 2 = some (Site.first.taken,some (1664,2)) := by rfl
example : test .first code_k_a_first 0 0x80000006 =
  some (Site.first.pass,some (1664,0x80000006)) := by rfl
example : test .first code_k_a_first 1 2 = some (Site.first.fail,none) := by rfl
example : test .second code_k_a_second 1 2 = some (Site.second.fail,none) := by rfl
example : test .second code_k_a_second 0 2 = some (Site.second.taken,some (1660,2)) := by rfl
example : test .second code_k_a_second 0x100000000 0xffff80000002 =
  some (Site.second.pass,some (1660,0x80000002)) := by rfl

-- Load the previous slot or alias the current one. Even a coincident
-- zero is a different observation if the read address changes.
example : test .second (replaceAt code_k_a_second 9 0xb85903a8) 0 0x80000002 =
  some (Site.second.taken,some (1664,0)) := by rfl
example : test .second (replaceAt code_k_a_second 9 0xb85903a8) 0 0 =
  some (Site.second.taken,some (1664,0)) := by rfl
example : test .second (replaceAt code_k_a_second 7 0xb818c3a0) 0 0x80000002 =
  some (Site.second.taken,some (1660,0)) := by rfl
example : test .first (replaceAt code_k_a_first 7 0xb81903a0) 0 6 =
  some (Site.first.taken,some (1664,0)) := by rfl

-- Invert the status, size and ASCII branches. Change the BL target.
example : test .first (replaceAt code_k_a_first 8 0x34013fc0) 1 2 =
  some (Site.first.taken,some (1664,2)) := by rfl
example : test .first (replaceAt code_k_a_first 16 0x54002f02) 0 2 =
  some (Site.first.pass,some (1664,2)) := by rfl
example : test .second (replaceAt code_k_a_second 15 0x37ffe0a8) 0 2 =
  some (Site.second.pass,some (1660,2)) := by rfl
example : test .first (replaceAt code_k_a_first 6 0x9403f203) 0 2 = none := by rfl
example : test .first (replaceAt code_k_a_first 9 0x38e16800) 0 2 = none := by rfl
example : test .second (replaceAt code_matched_b_second 9 0xb85903a8) 0 0x80000002 0x10021e69c =
  some (Site.second.taken,some (1664,0)) := by rfl

-- Only the first status field is SP-relative. A bad FP can alias
-- it with the result. Both fields at the second site use FP.
def wrongFrame : Regs := fun k => if k == 29 then 1216 else baseRegs k
example : ¬ Frame wrongFrame := by unfold Frame; decide +kernel
example : slot .first wrongFrame = saved .first wrongFrame := by rfl
example : slot .second wrongFrame ≠ saved .second wrongFrame := by decide +kernel
example : (trace (job .first code_k_a_first) (provider 0x10021e680 (fun _ => 17) 0 6)
    {r := wrongFrame} (fun _ => 41)).map (fun y => y.state.r 8) = some 0 := by rfl

-- Both one and three bytes of overlap corrupt bit 31 on hardware.
-- The raw cell map misses both errors. Admission rejects them.
def overlap (op : Nat) := replaceAt code_k_a_second 7 op
def misaligned (op : Nat) :=
  ∃ y, trace (job .second (overlap op)) (provider 0x10021e680 (fun _ => 17) 0 0x80000002)
    {r := baseRegs} (fun _ => 41) = some y ∧ Within (stack baseRegs) y.data

theorem rejectOffset (op : Nat) (a : Word)
    (cells : (trace (job .second (overlap op)) (provider 0x10021e680 (fun _ => 17) 0 0x80000002)
      {r := baseRegs} (fun _ => 41)).map (fun y => y.data.flatMap Event.cells) =
      some [a,1660,1660]) (bad : ¬(stack baseRegs).fits a false) : ¬ misaligned op := by
  rintro ⟨y,h,ok⟩
  rw [h,Option.map_some,Option.some.injEq] at cells
  exact bad (ok.writes a (by rw [cells];exact List.mem_cons_self))

example : test .second (overlap 0xb818d3a0) 0 0x80000002 =
  some (Site.second.pass,some (1660,0x80000002)) := by rfl
example : ¬ misaligned 0xb818d3a0 := rejectOffset _ 1661 rfl (by unfold Region.fits; decide +kernel)
example : test .second (overlap 0xb818f3a0) 0 0x80000002 =
  some (Site.second.pass,some (1660,0x80000002)) := by rfl
example : ¬ misaligned 0xb818f3a0 := rejectOffset _ 1663 rfl (by unfold Region.fits; decide +kernel)

-- An oversized count is possible under Delivered alone.
example : (run (job .first code_k_a_first) (provider 0x10021e680 (fun _ => 17) 0 7)
    {r := baseRegs} (fun _ => 41)).map (fun y => y.state.r 24) = some 10 := by rfl
example : Slice .first baseRegs := by unfold Slice; decide +kernel
example : FitsCount .first baseRegs 0x80000006 := by unfold FitsCount; decide +kernel
example : ¬ FitsCount .first baseRegs 7 := by unfold FitsCount; decide +kernel
example : ¬ Slice .first (fun k => if k == 23 then 10 else baseRegs k) := by
  unfold Slice; decide +kernel
example : ¬ Slice .first (fun k => if k == 26 then 0xfffffffffffffff8 else baseRegs k) := by
  unfold Slice; decide +kernel
example : ¬ Slice .second (fun k => if k == 20 then 0x80000003 else baseRegs k) := by
  unfold Slice; decide +kernel
def edgeRegs : Regs := fun k =>
  if k == 26 then 0 else if k == 20 || k == 23 then 0xffffffffffffffff else baseRegs k
def scratch : Regs := fun _ => 17
def cells0 : Memory := fun _ => 41

example : ∃ y, run (job .first code_k_a_first) (provider 0x10021e680 scratch 0 0)
    {r := edgeRegs} cells0 = some y ∧ y.state.r 24 = 0xffffffffffffffff := by
  have h := call_k_a_first edgeRegs scratch cells0 0 0 (by unfold Frame; decide +kernel)
  obtain ⟨y,eq,step,_⟩ := h.advance (by unfold Slice; decide +kernel) rfl
    (by unfold FitsCount; decide +kernel)
  exact ⟨y,eq,BitVec.eq_of_toNat_eq step⟩
example : ¬FitsCount .first edgeRegs 1 := by unfold FitsCount; decide +kernel
example : (run (job .first code_k_a_first) (provider 0x10021e680 scratch 0 1)
    {r := edgeRegs} cells0).map (fun y => y.state.r 24) = some 0 := by rfl

def flagResult (v : Word) :=
  (run (job .second code_k_a_second) (provider 0x10021e680 scratch 0 v)
    {r := baseRegs} cells0).map (fun y => (y.stop,y.state.r 2))
example : flagResult 0x7fffffff = some (.exit Site.second.taken,17) := by rfl
example : flagResult 0x80000000 = some (.exit Site.second.pass,0) := by rfl

-- Initialize with w0 instead of WZR. The callback overwrites the
-- cell. The terminal result survives but the exact history cannot.
def initW0 := replaceAt code_k_a_first 2 0xb81903a0
example : test .first initW0 0 2 = some (Site.first.taken,some (1664,2)) := by rfl
def oldest (y : Answer History) : Word :=
  match y.data.reverse with
  | .write w :: _ => w.value
  | _ => 0
example : ¬ Checked .first 0x10021e680 initW0 := by
  intro claim
  have bad := congrArg (Option.map oldest) (claim baseRegs scratch cells0 0 2)
  exact (by decide : (some (11 : Word)) ≠ some 0) bad

#print axioms Delivered.flag
#print axioms rejectOffset
#print axioms Delivered.extent
#print axioms Delivered.advance
"""


def script(meta, captures):
    lines = ["import VMStamp", "open Route Journal VMStamp",
             "set_option maxHeartbeats 2200000", "set_option maxRecDepth 12000",
             "#print axioms Route.Transport.run", "#print axioms Journal.project",
             "#print axioms Journal.frame"]
    for key in KEYS:
        for j,window in enumerate(captures[key]["windows"]):
            lines.append(proof(key,j,meta[key]["leaf"]["address"],window))
    lines.append(CONTROLS)
    return "\n".join(lines)+"\n"


def check(source):
    with TemporaryDirectory() as tmp:
        env = dict(os.environ, LEAN_PATH=tmp)
        def lean(*args):
            return sp.check_output(["lean","-j2","-M1500","-DwarningAsError=true",*args],
                                   cwd=HERE,env=env,text=True,stderr=sp.STDOUT)

        try:
            for name in ("Return","Route","Transport","Journal","VMStamp","EffectChecks"):
                lean("-o",Path(tmp)/(name+".olean"),name+".lean")
            path = Path(tmp)/"Cases.lean"
            audit_probe(lean,path)
            assert source.count("\nexample :")==39
            path.write_text(source)
            audit(lean(path),7+6*len(PAIRS)*len(SITES))
        except sp.CalledProcessError as e:
            print(e.output[:1200])
            raise SystemExit(1)


if __name__ == "__main__":
    if len(sys.argv)>2:
        raise SystemExit("usage: python3 -B handoff.py [frozen-build-directory]")
    root = Path(sys.argv[1]).resolve() if len(sys.argv)==2 else HERE
    path = root/"results/handoff.json"
    meta = json.loads((HERE/"results/build.json").read_text())
    prior = json.loads((HERE/"results/cuts.json").read_text())
    captures = capture(root,meta) if len(sys.argv)==2 else json.loads(path.read_text())
    validate(meta,prior,captures)
    check_pins(meta,prior,captures)
    check(script(meta,captures))
    if len(sys.argv)==2:
        path.write_text(json.dumps(captures,sort_keys=True,indent=2)+"\n")
    mode = "extracted images" if len(sys.argv)==2 else "pinned fixture replay"
    print(mode, "K and matched Rust, four distinct windows, eight conditional deliveries")
