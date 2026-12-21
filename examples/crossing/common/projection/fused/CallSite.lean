-- @ref LLP 0049.017.014#register-returns
import AccessWord
namespace Fused
open O2.ISA Arm64
set_option maxHeartbeats 3500000
set_option maxRecDepth 16000

local macro "word" : tactic => `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

-- Register moves at the C boundary. The upper bits of the word
-- index are unconstrained and must disappear before the call.
local macro "moveX " v:term : tactic => `(tactic|
  (refine result (0#64 ||| ($v <<< 0)) (fun _ _ => rfl) ?_
   simp only [BitVec.zero_or,BitVec.shiftLeft_zero]))

local macro "moveW " v:term : tactic => `(tactic|
  (refine result (narrow (widen (low (0#64 ||| widen (low (narrow $v) <<< 0)))))
      (fun _ _ => rfl) ?_
   simp only [BitVec.zero_or,BitVec.shiftLeft_zero,narrow,lowWiden]
   rfl))

theorem scale (v : I) :
    narrow (narrow (narrow (narrow (widen v)) >>> 2)) = widen (v >>> 2) := by
  simp only [narrow,lowWiden]
  apply BitVec.eq_of_toNat_eq
  simp [low,wide]
  omega

def field (s : K) (d : U) := s.x 0 + d
def addr (s : K) (d : U) := s.mem.read64 (field s d)
def count (s : K) (d : U) := s.mem.read32 (field s d)

structure Header (s : K) : Prop where
  owner : s.mem.canRead (field s 64) 8
  ids : s.mem.canRead (field s 96) 8
  pins : s.mem.canRead (field s 104) 8
  lengths : s.mem.canRead (field s 112) 8
  slab : s.mem.canRead (field s 120) 8
  readers : s.mem.canRead (field s 128) 4
  banks : s.mem.canRead (field s 132) 4
  width : s.mem.canRead (field s 136) 4
  bytes : s.mem.canRead (field s 140) 4

def saved (s : K) :=
  let u := (s.set 15 (s.x 4)).set 16 (s.x 30)
  ((u.set 14 (widen (s.w 3))).set 4 (s.x 2)).set 3 (s.x 1)

def tables (s : K) :=
  let u := ((saved s).set 2 (addr s 64)).set 5 (addr s 104)
  let v := (u.set 7 (addr s 112)).set 10 (widen (count s 132))
  v.set 11 (addr s 120)

def beforeCall (s : K) :=
  let u := ((tables s).set 12 (widen (count s 140))).set 12 (widen (count s 140 >>> 2))
  let v := (u.set 13 (widen (count s 136))).set 13 (widen (count s 136 >>> 2))
  let t := (v.set 1 (widen (count s 128))).set 6 (widen (count s 128))
  t.set 0 (addr s 96)

def arguments (s : K) := (beforeCall s).set 30 (loc bridgePC 18)

variable {s : K}

theorem stash (s : K) : Leg bridge 0 s (some 5) (saved s) := by
  have p0 : Leg bridge 0 s (some 1) (s.set 15 (s.x 4)) := by
    apply along (show CorrectAt bridge 0 (.logicalShift .W64 .ORR (.gpr 15) .xzr
      (.gpr 4) .LSL 0) by word)
    moveX (s.x 4)
  let a := s.set 15 (s.x 4)
  let b := a.set 16 (s.x 30)
  let c := b.set 14 (widen (s.w 3))
  let d := c.set 4 (s.x 2)
  have p1 : Leg bridge 1 a (some 2) b := by
    apply along (show CorrectAt bridge 1 (.logicalShift .W64 .ORR (.gpr 16) .xzr
      (.gpr 30) .LSL 0) by word)
    moveX (s.x 30)
  have p2 : Leg bridge 2 b (some 3) c := by
    apply along (show CorrectAt bridge 2 (.logicalShift .W32 .ORR (.gpr 14) .xzr
      (.gpr 3) .LSL 0) by word)
    moveW (s.x 3)
  have p3 : Leg bridge 3 c (some 4) d := by
    apply along (show CorrectAt bridge 3 (.logicalShift .W64 .ORR (.gpr 4) .xzr
      (.gpr 2) .LSL 0) by word)
    moveX (s.x 2)
  refine p0.next (p1.next (p2.next (p3.next ?_)))
  apply along (show CorrectAt bridge 4 (.logicalShift .W64 .ORR (.gpr 3) .xzr
    (.gpr 1) .LSL 0) by word)
  moveX (s.x 1)

local macro "fieldX " state:term "," reg:term "," source:term "," off:term "," ok:term : tactic =>
  `(tactic|
    (intro q pc
     change (if !(K.mem $source).canRead (field $source $off) 8 then _
       else (K.set $state $reg (addr $source $off)).place q (pc+4)) = _
     rw [($ok)]; rfl))

local macro "fieldW " state:term "," reg:term "," source:term "," off:term "," ok:term : tactic =>
  `(tactic|
    (intro q pc
     change (if !(K.mem $source).canRead (field $source $off) 4 then _
       else (K.set $state $reg (narrow (widen (count $source $off)))).place q (pc+4)) = _
     rw [($ok)]; simp only [narrow,lowWiden]; rfl))

theorem getTables (h : Header s) : Leg bridge 5 (saved s) (some 10) (tables s) := by
  let a := saved s
  let b := a.set 2 (addr s 64)
  let c := b.set 5 (addr s 104)
  let d := c.set 7 (addr s 112)
  let e := d.set 10 (widen (count s 132))
  have p : Leg bridge 5 a (some 6) b := by
    apply along (show CorrectAt bridge 5 (.ldr .W64 .X64 false (.gpr 2) (.Offset (.gpr 0) 64)) by word)
    fieldX a, 2, s, 64, h.owner
  have r : Leg bridge 6 b (some 7) c := by
    apply along (show CorrectAt bridge 6 (.ldr .W64 .X64 false (.gpr 5) (.Offset (.gpr 0) 104)) by word)
    fieldX b, 5, s, 104, h.pins
  have t : Leg bridge 7 c (some 8) d := by
    apply along (show CorrectAt bridge 7 (.ldr .W64 .X64 false (.gpr 7) (.Offset (.gpr 0) 112)) by word)
    fieldX c, 7, s, 112, h.lengths
  have u : Leg bridge 8 d (some 9) e := by
    apply along (show CorrectAt bridge 8 (.ldr .W32 .W32 false (.gpr 10) (.Offset (.gpr 0) 132)) by word)
    fieldW d, 10, s, 132, h.banks
  refine p.next (r.next (t.next (u.next ?_)))
  apply along (show CorrectAt bridge 9 (.ldr .W64 .X64 false (.gpr 11) (.Offset (.gpr 0) 120)) by word)
  fieldX e, 11, s, 120, h.slab

theorem getCounts (h : Header s) : Leg bridge 10 (tables s) (some 17) (beforeCall s) := by
  let a := tables s
  let b := a.set 12 (widen (count s 140))
  let c := b.set 12 (widen (count s 140 >>> 2))
  let d := c.set 13 (widen (count s 136))
  let e := d.set 13 (widen (count s 136 >>> 2))
  let y := e.set 1 (widen (count s 128))
  let z := y.set 6 (widen (count s 128))
  have p : Leg bridge 10 a (some 11) b := by
    apply along (show CorrectAt bridge 10 (.ldr .W32 .W32 false (.gpr 12) (.Offset (.gpr 0) 140)) by word)
    fieldW a, 12, s, 140, h.bytes
  have r : Leg bridge 11 b (some 12) c := by
    apply along (show CorrectAt bridge 11 (.bitfield .W32 .UBFM (.gpr 12) (.gpr 12) 2 31) by word)
    exact result _ (fun _ _ => rfl) (scale (count s 140))
  have t : Leg bridge 12 c (some 13) d := by
    apply along (show CorrectAt bridge 12 (.ldr .W32 .W32 false (.gpr 13) (.Offset (.gpr 0) 136)) by word)
    fieldW c, 13, s, 136, h.width
  have u : Leg bridge 13 d (some 14) e := by
    apply along (show CorrectAt bridge 13 (.bitfield .W32 .UBFM (.gpr 13) (.gpr 13) 2 31) by word)
    exact result _ (fun _ _ => rfl) (scale (count s 136))
  have v : Leg bridge 14 e (some 15) y := by
    apply along (show CorrectAt bridge 14 (.ldr .W32 .W32 false (.gpr 1) (.Offset (.gpr 0) 128)) by word)
    fieldW e, 1, s, 128, h.readers
  have w : Leg bridge 15 y (some 16) z := by
    apply along (show CorrectAt bridge 15 (.logicalShift .W32 .ORR (.gpr 6) .xzr
      (.gpr 1) .LSL 0) by word)
    refine result (narrow (widen (low (0#64 ||| widen (low (narrow (widen (count s 128))) <<< 0)))))
      (fun _ _ => rfl) ?_
    simp only [BitVec.zero_or,BitVec.shiftLeft_zero,narrow,lowWiden]
  refine p.next (r.next (t.next (u.next (v.next (w.next ?_)))))
  apply along (show CorrectAt bridge 16 (.ldr .W64 .X64 false (.gpr 0) (.Offset (.gpr 0) 96)) by word)
  fieldX z, 0, s, 96, h.ids

-- The linked branch must reach this reader itself. In particular no
-- linker stub may use the saved return address in x16.
def callOffset := loc readerPC 0 - loc bridgePC 17

theorem call (h : Header s) (code : Loaded bridge s.mem bridgePC) (q : CPU) (prog : Program) :
    Path prog (s.place q (loc bridgePC 0)) ((arguments s).place q (loc readerPC 0)) := by
  have pre := (stash s).next ((getTables h).next (getCounts h))
  refine (pre q prog bridgePC code).join ?_
  obtain ⟨small,decoded,ordinary⟩ : CorrectAt bridge 17 (.bl callOffset) := by word
  obtain ⟨aligned,permitted,bits⟩ := code 17 small
  have target : execInstPure (.bl callOffset) ((beforeCall s).place q (loc bridgePC 17)) =
      (arguments s).place q (loc readerPC 0) := by rfl
  rw [←target]
  refine Path.once rfl ?_ ordinary
  change CpuProgram.fetchMem prog s.mem (loc bridgePC 17) = some (.bl callOffset)
  simp [CpuProgram.fetchMem,aligned,permitted,bits,decoded]

#print axioms call
end Fused
