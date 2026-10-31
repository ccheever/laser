import Lz4W.Paths.LState

/-! [inferred] Each exact tail bit either skips its transfer or copies exactly
the selected width. No readable or writable padding is required.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — 8/4/2/1 literal tails.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def tailPart (rem bit : Nat) : Nat := if (BitVec.ofNat 64 rem).getLsbD bit then 2^bit else 0

theorem tailParts (rem : Nat) (hr : rem < 16) :
    tailPart rem 3 + tailPart rem 2 + tailPart rem 1 + tailPart rem 0 = rem := by
  have h : ∀ r : Fin 16,
      tailPart r.val 3 + tailPart r.val 2 + tailPart r.val 1 + tailPart r.val 0 = r.val := by decide
  exact h ⟨rem,hr⟩

theorem tail_stage (c : Context) (a : Abstract.State) (original s : State)
    (copied rem j bit : Nat) (size : Size)
    (h : LiteralState c a original s copied) (hpc : s.pc = pc c j)
    (hx7 : s.x 7 = BitVec.ofNat 64 rem) (hj : j+2 < 250)
    (htest : word j = .testBranch false 7 bit 12)
    (hload : word (j+1) = literalLoad size)
    (hstore : word (j+2) = literalStore size)
    (hsize : size.bytes = 2^bit)
    (hin : a.pos+copied+tailPart rem bit ≤ c.args.n)
    (hout : a.out.size+copied+tailPart rem bit ≤ c.args.cap) :
    ∃ t k, 0 < k ∧ k ≤ 3 ∧ Segment c s t k ∧
      LiteralState c a original t (copied+tailPart rem bit) ∧
      t.pc = pc c (j+3) ∧ t.x 7 = BitVec.ofNat 64 rem := by
  let test : Instr := .testBranch false 7 bit 12
  let u := exec test s
  have hi : Image.instructions[j]? = some test := by rw [word_at j (by omega), htest]
  have hs := segment_step_at c s h.image j test hi hpc (access_none rfl)
  have hu : LiteralState c a original u copied :=
    h.forward hs rfl rfl rfl (by intro r hr; rfl)
  have ux7 : u.x 7 = BitVec.ofNat 64 rem := hx7
  by_cases active : (BitVec.ofNat 64 rem).getLsbD bit = true
  · have hpart : tailPart rem bit = size.bytes := by simp [tailPart, active, hsize]
    have upc : u.pc = pc c (j+1) := by
      simp [u, test, exec, State.readX, hx7, active, hpc, pc, ptr,
        Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
    have hin' : a.pos+copied+size.bytes ≤ c.args.n := by simpa [hpart] using hin
    have hout' : a.out.size+copied+size.bytes ≤ c.args.cap := by simpa [hpart] using hout
    have hl : Image.instructions[j+1]? = some (literalLoad size) := by
      rw [word_at (j+1) (by omega), hload]
    have ht : Image.instructions[(j+1)+1]? = some (literalStore size) := by
      rw [show (j+1)+1 = j+2 by omega, word_at (j+2) hj, hstore]
    have hc := literalTransfer_segment c size u (j+1) hu.image upc hl ht
      (a.pos+copied) (a.out.size+copied) hu.x0 hu.x2 hin' hout'
    refine ⟨literalTransfer size u, 3, by decide, by decide,
      segment_trans c s u _ 1 2 hs hc, ?_, ?_, ?_⟩
    · simpa only [hpart] using hu.transfer size hin' hout'
    · rw [literalTransfer_pc, upc]
      simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
    · exact (literalTransfer_other size u 7 (by decide) (by decide) (by decide)).trans ux7
  · have hpart : tailPart rem bit = 0 := by simp [tailPart, active]
    refine ⟨u, 1, by decide, by decide, hs, ?_, ?_, ux7⟩
    · simpa only [hpart, Nat.add_zero] using hu
    · have hb : (BitVec.ofNat 64 rem).getLsbD bit = false := Bool.eq_false_iff.mpr active
      simp [u, test, exec, State.readX, hx7, hb, hpc, pc, ptr,
        Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

end Lz4W.Paths.L
