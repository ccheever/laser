"""LLP 0049.017.014. Bind the linked scalar bodies to both Ibex JSON callers."""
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


BODIES = {
    "k": "eb04c546878bdfb2e9650d790acbcd2b185de6ffa3202e1ac53f8d7c54d9ed1f",
    "matched": "d15a7b3611fcbdbe37dfe6fdd8e9ba9706429c53a56db3852497e5baaf2a5c0f",
}


def leaf_bytes(key, leaf):
    data = bytes.fromhex(leaf["hex"])
    assert len(data) == (112 if key.startswith("k_") else 100)
    assert hashlib.sha256(data).hexdigest() == BODIES[key.split("_")[0]]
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
        for change in (dict(hex=""),dict(hex="00000000"+leaf["hex"][8:]),dict(hex=leaf["hex"][:-8]),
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


def image(name,leaf):
    kind = "laser" if name.startswith("k_") else "matched"
    pc = int(leaf["address"],16)
    words = struct.iter_unpack("<I",leaf_bytes(name,leaf))
    code = [(pc+4*j,w) for j,(w,) in enumerate(words)]
    return f"""
def leaf_{name} : ByteLeaf.Text := ⟨{pc},{code}⟩
theorem enter_{name} : LoopBody.Launch .{kind} leaf_{name} := by
  intro bytes s n
  rfl
theorem lap_{name} : LoopBody.Lap .{kind} leaf_{name} := by
  intro bytes s l n
  rfl
theorem worker_{name} : RunScan.Verified leaf_{name} (RunScan.allowance .{kind}) :=
  RunScan.supply enter_{name} lap_{name}
#print axioms enter_{name}
#print axioms lap_{name}
#print axioms worker_{name}
"""


def proof(name, i, target, window):
    site,pc,n = SITES[i]
    words = struct.unpack(f"<{n}I",bytes.fromhex(window))
    code = [(pc-24+4*k,w) for k,w in enumerate(words)]
    tag = name+"_"+site
    text = f"def code_{tag} : Code := {code}\n"
    if name.startswith("matched_"):
        kind = "matched"
        peer = "k_"+name[-1]+"_"+site
        text += f"""
theorem same_{tag} : code_{tag} = code_{peer} := by rfl
theorem status_{tag} : Checked .{site} {target} code_{tag} := by
  rw [same_{tag}]
  exact status_{peer}
#print axioms same_{tag}
"""
    else:
        kind = "laser"
        text += f"""
theorem start_{tag} : VMStamp.Prefix .{site} {target} code_{tag} := by
  intro r m c n
  rfl
theorem spill_{tag} : Spill .{site} {target} code_{tag} := by
  intro r other m status value c n
  rfl
theorem load_{tag} : CheckedLoad .{site} code_{tag} := by
  intro t l c m
  rfl
theorem use_{tag} : Consumer .{site} code_{tag} := by
  intro a log c m
  rfl
theorem status_{tag} : Checked .{site} {target} code_{tag} :=
  quoted start_{tag} spill_{tag} load_{tag} use_{tag}
#print axioms start_{tag}
#print axioms spill_{tag}
#print axioms load_{tag}
#print axioms use_{tag}
"""
    return text+f"""
theorem call_{tag} (r other : Regs) (m : Memory) (status value : Word) (layout : Frame r) :
    Delivered .{site} {target} code_{tag} r other m status value
      (provider {target} other status value) :=
  delivery status_{tag} r other m status value layout _ rfl
theorem through_{tag} :
    Mount.Through leaf_{name} (RunScan.allowance .{kind}) .{site} code_{tag} :=
  Mount.install worker_{name} status_{tag}
#print axioms status_{tag}
#print axioms call_{tag}
#print axioms through_{tag}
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
  have bad := congrArg (Option.map oldest) (claim baseRegs scratch cells0 0 2 (provider 0x10021e680 scratch 0 2) rfl)
  exact (by decide : (some (11 : Word)) ≠ some 0) bad

#print axioms Delivered.flag
#print axioms rejectOffset
#print axioms Delivered.extent
#print axioms Delivered.advance

open LeafChecks

-- These cases run the provider on words from the linked image.
#guard logOf (probe leaf_k_a .laser 0 0 0) = some [.write 1664 0x80000000]
#guard logOf (probe leaf_matched_b .matched 0 0 0) = some [.write 1664 0x80000000]
#guard logOf (probe leaf_k_b .laser 2 34 128) =
    some [.write 1664 0x80000000,.read 67 34]
#guard logOf (probe leaf_matched_a .matched 2 34 128) =
    some [.write 1664 0x80000000,.read 67 34]
#guard logOf (probe leaf_k_a .laser 3 128 0xff22) =
    some [.write 1664 1,.read 68 34,.read 67 128]
#guard logOf (probe leaf_matched_b .matched 3 128 0xff22) =
    some [.write 1664 1,.read 68 34,.read 67 128]
#guard logOf (probe leaf_matched_b .matched 2 65 66) =
    some [.write 1664 0x80000002,.read 68 66,.read 67 65]

-- An added read sees the same value outside the loan. The output
-- agrees. Duplicating the delimiter or going past it also leaves the
-- exact answer for this input unchanged.
def extra (w : Nat) := LeafChecks.change leaf_k_a 19 w
#guard logOf (probe (extra 0x3868680c) .laser 3 128 0xff22) =
    some [.write 1664 1,.read 68 34,.read 68 34,.read 67 128]
#guard logOf (probe (extra 0x386d680c) .laser 3 128 0xff22) =
    some [.write 1664 1,.read 78 34,.read 68 34,.read 67 128]
#guard logOf (probe (LeafChecks.change leaf_k_b 20 0xb9000448) .laser 2 34 128) =
    some [.write 1668 0x80000000,.read 67 34]
#guard logOf (probe (LeafChecks.change leaf_k_b 10 0x71008d9f) .laser 2 34 128) =
    some [.write 1664 2,.read 68 128,.read 67 34]

theorem forbidden : ¬ RunScan.Verified (extra 0x386d680c) (RunScan.allowance .laser) := by
  intro provides
  obtain ⟨y,h,_,_,_,log⟩ := provides _ _ _ dirty
  have wrong := congrArg logOf h
  rw [show logOf (some y) = some y.log by rfl,log] at wrong
  have impossible : some [ByteLeaf.Event.write 1664 1,.read 78 34,.read 68 34,.read 67 128] ≠
      some [.write 1664 1,.read 68 34,.read 67 128] := by decide +kernel
  exact impossible wrong

-- MOVI D8 in place of MOV x8,x1. A full scan already has x8 = length.
def clobber := LeafChecks.change leaf_matched_a 16 0x4f00e408
#guard (probe clobber .matched 1 65 0).map (fun y => (y.r 40,y.log)) =
    some (0,[.write 1664 0x80000001,.read 67 65])
theorem lostD8 : ¬RunScan.Verified clobber (RunScan.allowance .matched) := by
  intro provides
  obtain ⟨y,h,_,keep,_⟩ := provides _ _ _ one
  have wrong := congrArg (Option.map (fun t : ByteLeaf.ReturnState => t.r 40)) h
  rw [Option.map_some,keep 40 (by decide)] at wrong
  exact (by decide : some (0 : Word) ≠ some 11) wrong

def wrongRet := LeafChecks.change leaf_k_b 22 0xd65f0220
#guard (Mount.invoke wrongRet (RunScan.allowance .laser) wrongRet.pc
    {r := args 2} (buffer 34 128)).isSome = false

def sampleRegs (n : Word) : Regs := fun i => if i == 20 then 3+n else baseRegs i
def integrated (p : ByteLeaf.Text) (k : LoopBody.Shape) (i : Site) (code : Code)
    (n first tail : Word) :=
  let r := sampleRegs n
  (run (job i code) (Mount.invoke p (RunScan.allowance k))
    {r := r} (buffer first tail)).map (fun y => (y.stop,y.data (slot i r),y.state.r 24,y.state.r 2))
#guard integrated leaf_k_a .laser .first code_k_a_first 0 0 0 =
    some (.exit Site.first.pass,0x80000000,3,1664)
#guard integrated leaf_matched_b .matched .first code_matched_b_first 3 128 0xff22 =
    some (.exit Site.first.taken,1,4,1664)
#guard integrated leaf_k_b .laser .second code_k_b_second 2 65 66 =
    some (.exit Site.second.pass,0x80000002,11,2)
#guard integrated leaf_matched_a .matched .second code_matched_a_second 2 34 128 =
    some (.exit Site.second.pass,0x80000000,11,0)
#guard integrated leaf_k_a .laser .second code_k_a_second 3 128 0xff22 =
    some (.exit Site.second.taken,1,11,1660)
theorem borrowed : Mount.Loan .first (sampleRegs 3) (buffer 128 0xff22) [128,34,255] := by
  constructor <;> first | exact ⟨rfl,rfl,rfl,trivial⟩ | unfold Frame; decide +kernel |
    unfold Slice; decide +kernel | unfold ByteView.Apart; decide +kernel | decide +kernel

-- These callers have valid frame geometry, readable suffixes and
-- valid arithmetic but would destroy a live part of the input.
def aliasRegs (a cursor total : Word) : Regs := fun
  | 26 => a | 23 => cursor | 20 => total | i => baseRegs i
def overlaps := aliasRegs 1661 3 4
def consumed := aliasRegs 1664 112 113
def near := aliasRegs 1100 3 4
def letter : Memory := fun _ => 0x41414141
example : ¬ Mount.Loan .first overlaps letter [65] := by
  intro h
  exact (by decide +kernel : ¬(4 = 0 ∨ 1661+4 ≤ 1664 ∨ 1664+4 ≤ 1661)) h.away.1
example : ¬ Mount.Loan .first consumed letter [65] := by
  intro h
  exact (by decide +kernel : ¬(113 = 0 ∨ 1664+113 ≤ 1664 ∨ 1664+4 ≤ 1664)) h.away.1
example : Mount.Loan .first near letter [65] := by
  constructor <;> first | exact ⟨rfl,trivial⟩ | unfold Frame; decide +kernel |
    unfold Slice; decide +kernel | unfold ByteView.Apart; decide +kernel | decide +kernel
example : ¬ Mount.Loan .first (aliasRegs 0 0 0) letter [] := fun h => h.nonnull rfl
example : ¬ Slice .first (aliasRegs 0 0 0x80000000) := by unfold Slice; decide +kernel

theorem badLink : ¬ RunScan.Verified wrongRet (RunScan.allowance .laser) := by
  intro provides
  obtain ⟨y,h,link,_⟩ := provides _ _ _ dirty
  have wrong := congrArg (Option.map ByteLeaf.ReturnState.link) h
  rw [Option.map_some,link] at wrong
  exact (by decide : some (11 : Word) ≠ some 400) wrong

-- An additional load or store can survive integrated answer tests.
-- The mandatory body history rejects both.
#guard integrated (extra 0x386d680c) .laser .first code_k_a_first 3 128 0xff22 =
    some (.exit Site.first.taken,1,4,1664)
#guard integrated (extra 0xb9000449) .laser .first code_k_a_first 3 128 0xff22 =
    some (.exit Site.first.taken,1,4,1664)
theorem stray (op : Nat)
    (bad : logOf ((extra op).run (Mount.input .first (sampleRegs 3) (buffer 128 0xff22))
      0 (RunScan.allowance .laser 3) (entry .first (sampleRegs 3)) []) ≠
      some [.write 1664 1,.read 68 34,.read 67 128]) :
    ¬ Mount.Through (extra op) (RunScan.allowance .laser) .first code_k_a_first := by
  intro executes
  obtain ⟨y,⟨h,_,_,_,_,log⟩,_⟩ := executes _ _ _ borrowed
  apply bad
  exact (congrArg logOf h).trans (congrArg some log)

theorem readPast : ¬ Mount.Through (extra 0x386d680c) (RunScan.allowance .laser)
    .first code_k_a_first := by
  apply stray
  decide +kernel
theorem writePast : ¬ Mount.Through (extra 0xb9000449) (RunScan.allowance .laser)
    .first code_k_a_first := by
  apply stray
  decide +kernel

-- D15 must survive, D16 may change. Both experiments substitute a
-- scratch assignment after the last iteration, keeping the output.
def clobberReg (op i : Nat) :=
  (probe (LeafChecks.change leaf_matched_a 16 op) .matched 1 65 0).map (fun y => (y.r i,y.log))
#guard clobberReg 0x4f00e40f 47 = some (0,[.write 1664 0x80000001,.read 67 65])
#guard clobberReg 0x4f00e410 48 = some (0,[.write 1664 0x80000001,.read 67 65])
#guard clobberReg 0xaa0103f3 19 = some (0x1234567800000001,[.write 1664 0x80000001,.read 67 65])
example : ByteLeaf.Saved (args 1) (({r := args 1} : State).set 48 0).r := by
  intro i hi
  simp [State.set,show i ≠ 48 by omega]
example : ¬ByteLeaf.Saved (args 1) (({r := args 1} : State).set 47 0).r := by
  intro h
  exact (by decide : (0 : Word) ≠ 11) (h 47 (by decide))
example : ¬ByteLeaf.Saved (args 1) (({r := args 1} : State).set 19 0).r := by
  intro h
  exact (by decide : (0 : Word) ≠ 11) (h 19 (by decide))

-- Both the output and status writes count. An empty interval can
-- point inside either cell without sharing a byte.
example : ¬ Mount.Loan .first (aliasRegs 1104 0 1) letter [65] := by
  intro h
  exact (by decide +kernel : ¬(1 = 0 ∨ 1104+1 ≤ 1104 ∨ 1104+4 ≤ 1104)) h.away.2
example : ¬ Mount.Loan .first (aliasRegs 0 1 2) letter [65] := fun h => h.nonnull rfl
example : Mount.Loan .first (aliasRegs 1665 0 0) letter [] := by
  constructor <;> first | exact True.intro | unfold Frame; decide +kernel |
    unfold Slice; decide +kernel | unfold ByteView.Apart; decide +kernel | decide +kernel
example : Mount.Loan .second (sampleRegs 3) (buffer 128 0xff22) [128,34,255] := by
  constructor <;> first | exact ⟨rfl,rfl,rfl,trivial⟩ | unfold Frame; decide +kernel |
    unfold Slice; decide +kernel | unfold ByteView.Apart; decide +kernel | decide +kernel
example : Slice .first (aliasRegs 1 0 0x7fffffff) := by unfold Slice; decide +kernel

theorem readTwice : ¬ Mount.Through (extra 0x3868680c) (RunScan.allowance .laser)
    .first code_k_a_first := by
  apply stray
  decide +kernel
#print axioms readTwice

#print axioms borrowed
#print axioms readPast
#print axioms writePast
#print axioms badLink
#print axioms forbidden
#print axioms lostD8
#print axioms ByteView.frame
#print axioms ByteView.bytesAt
#print axioms LeafChecks.live
#print axioms LeafChecks.maximumCases
#print axioms ByteLeaf.correspondence
#print axioms Mount.install
#print axioms RunScan.supply
"""


def script(meta, captures):
    lines = ["import LeafChecks", "open Route Journal VMStamp",
             "set_option maxHeartbeats 2200000", "set_option maxRecDepth 12000",
             "#print axioms Route.Transport.run", "#print axioms Journal.project",
             "#print axioms Journal.frame"]
    for key in KEYS:
        lines.append(image(key,meta[key]["leaf"]))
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
            for name in ("Return","Route","Transport","Journal","VMStamp","EffectChecks",
                         "Use","Prefix","ByteView","ByteLeaf","ReplayLeaf","LoopBody","ScanLaw","RunScan",
                         "Mount","LeafChecks"):
                lean("-o",Path(tmp)/(name+".olean"),name+".lean")
            path = Path(tmp)/"Cases.lean"
            audit_probe(lean,path)
            assert source.count("\nexample :")==52
            assert source.count("\n#guard ")==23
            path.write_text(source)
            audit(lean(path),21+3*len(KEYS)+11*len(PAIRS)*len(SITES))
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
    print(mode, "K and matched Rust, four distinct windows, eight calls through scalar bodies")
