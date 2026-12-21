-- @ref LLP 0049.017.014#chunk-contracts
import StageEntry

namespace StageISA
open O2.ISA
set_option maxHeartbeats 1600000
set_option maxRecDepth 6000

def transfer (m : Mem) (x y : U) := m.write64 y (m.read64 x)

theorem readHalves (m : Mem) (x : U) :
    m.read64 x = m.read32 (x+4) ++ m.read32 x := by
  simp only [AsmCore.Mem.read64,AsmCore.Mem.read32,BitVec.add_assoc]
  have join (a b c d e f g h : BitVec 8) :
      a ++ b ++ c ++ d ++ e ++ f ++ g ++ h = (a ++ b ++ c ++ d) ++ (e ++ f ++ g ++ h) := by
    rw [BitVec.append_assoc',BitVec.append_assoc',BitVec.append_assoc']
    rfl
  exact join _ _ _ _ _ _ _ _

theorem writeHalves (m : Mem) (y v : U) :
    m.write64 y v =
      (m.write32 y (low v)).write32 (y+4) (v.extractLsb' 32 32) := by
  simp only [AsmCore.Mem.write64,AsmCore.Mem.write32,BitVec.add_assoc]
  have hi (j : Nat) (ok : j+8 ≤ 32) :
      (v.extractLsb' 32 32).extractLsb' j 8 = v.extractLsb' (32+j) 8 := by
    ext k hk
    simp [show j+k < 32 by omega,Nat.add_assoc]
  simp (disch := decide) only [low,BitVec.truncate,BitVec.extractLsb'_setWidth_of_le,
    hi]
  rfl

theorem halves (m : Mem) (x y : U) :
    (m.write32 y (m.read32 x)).write32 (y+4) (m.read32 (x+4)) = transfer m x y := by
  rw [transfer,readHalves,writeHalves]
  have cuts (a b : I) : (low (a++b), (a++b).extractLsb' 32 32) = (b,a) := by
    unfold low; bv_decide
  obtain ⟨a,b⟩ := Prod.mk.inj (cuts (m.read32 (x+4)) (m.read32 x))
  rw [a,b]

theorem parts (m : Mem) (x : U) (f : Option AsmCore.Perm → Bool) :
    m.allPerm f x 8 = (m.allPerm f x 4 && m.allPerm f (x+4) 4) := by
  simp only [AsmCore.Mem.allPerm,Bool.and_true,Bool.and_assoc,BitVec.add_assoc]
  rfl

theorem readParts (m : Mem) (x : U) :
    m.canRead x 8 = (m.canRead x 4 && m.canRead (x+4) 4) := by
  simp only [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true,parts]

-- A local obligation for the portion of the path that touches payloads.
-- Each implementation chooses how to realize this exact memory update.
def Copy (w : List I) (pair : Bool) :=
  ∀ s : K, s.mem.canRead (s.x 0) 8 → s.mem.canWrite (s.x 2) 8 →
    ∃ t, Leg w 5 s (some 7) t ∧ kept pair s t ∧ t.x 0 = s.x 0 ∧ t.x 1 = s.x 1 ∧
      t.x 2 = s.x 2 ∧ t.mem = transfer s.mem (s.x 0) (s.x 2)

variable {w : List I}

theorem wide
    (ld : CorrectAt w 5 (.ldr .W64 .X64 false (.gpr 8) (.Offset (.gpr 0) 0)))
    (st : CorrectAt w 6 (.str .X64 (.gpr 8) (.Offset (.gpr 2) 0))) : Copy w false := by
  intro s rd wr
  let a := s.set 8 (s.mem.read64 (s.x 0))
  let t := {a with mem := transfer s.mem (s.x 0) (s.x 2)}
  have read : Leg w 5 s (some 6) a := by
    apply along ld
    intro q pc
    change (if !s.mem.canRead (s.x 0+0) 8 then _
      else (s.set 8 (s.mem.read64 (s.x 0+0))).place q (pc+4)) = _
    rw [show s.x 0+0 = s.x 0 from BitVec.add_zero _,rd]
    rfl
  have put : Leg w 6 a (some 7) t := by
    apply along st
    intro q pc
    change (if !s.mem.canWrite (s.x 2+0) 8 then _
      else K.place {a with mem := transfer s.mem (s.x 0) (s.x 2+0)} q (pc+4)) = _
    rw [show s.x 2+0 = s.x 2 from BitVec.add_zero _,wr]
    rfl
  refine ⟨t,read.next put,⟨rfl,?_⟩,rfl,rfl,rfl,rfl⟩
  intro r _ _ _ h _
  simp only [t,a,K.x,K.set,Arm64.RegFile.read,Arm64.RegFile.write,ite_eq_right h]

theorem split
    (ld : CorrectAt w 5 (.ldp .W32 false (.gpr 8) (.gpr 9) (.Offset (.gpr 0) 0)))
    (st : CorrectAt w 6 (.stp .W32 (.gpr 8) (.gpr 9) (.Offset (.gpr 2) 0))) : Copy w true := by
  intro s rd wr
  let load := fun x => widen (s.mem.read32 x)
  let a := (s.set 8 (load (s.x 0))).set 9 (load (s.x 0+4))
  let t := {a with mem := transfer s.mem (s.x 0) (s.x 2)}
  have read : Leg w 5 s (some 6) a := by
    apply along ld
    intro q pc
    change (if !(s.mem.canRead (s.x 0+0) 4 && s.mem.canRead (s.x 0+0+4) 4) then _
      else ((s.set 8 (narrow (load (s.x 0+0)))).set 9
        (narrow (load (s.x 0+0+4)))).place q (pc+4)) = _
    rw [show s.x 0+0 = s.x 0 from BitVec.add_zero _,← readParts,rd]
    simp only [load,narrow,lowWiden]
    rfl
  have put : Leg w 6 a (some 7) t := by
    apply along st
    intro q pc
    change (if !(s.mem.canWrite (s.x 2+0) 4 && s.mem.canWrite (s.x 2+0+4) 4) then _
      else K.place {a with mem :=
        ((s.mem.write32 (s.x 2+0) (low (load (s.x 0)))).write32 (s.x 2+0+4)
          (low (load (s.x 0+4))))} q (pc+4)) = _
    have both : (s.mem.canWrite (s.x 2) 4 && s.mem.canWrite (s.x 2+4) 4) =
        s.mem.canWrite (s.x 2) 8 := (parts _ _ _).symm
    rw [show s.x 2+0 = s.x 2 from BitVec.add_zero _,both,wr]
    simp only [load,lowWiden,halves]
    rfl
  refine ⟨t,read.next put,⟨rfl,?_⟩,rfl,rfl,rfl,rfl⟩
  intro r _ _ _ h k
  have n := k.resolve_right (by decide)
  simp only [t,a,K.x,K.set,Arm64.RegFile.read,Arm64.RegFile.write,ite_eq_right h,ite_eq_right n]

end StageISA
