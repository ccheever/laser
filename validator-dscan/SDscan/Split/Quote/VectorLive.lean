import SDscan.Split.Quote.LiveWrites
import SDscan.Split.Quote.BranchLive

/-! [inferred] Reuse the semantic demand mask for unchanged NEON words in
the predecessor's two identifier scans. Equal lane inputs yield equal vector
or scalar outputs; other registers follow the checked carry obligation.
-- @ref LLP 0002.003#34-producers — replay vector semantics after a quote substitution.
-/
namespace SDscan.Split.Quote
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def vectorControl : Instr → Bool
  | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. | .vecToGP .. => true
  | _ => false

theorem vector_live (instruction : Instr) (eligible : vectorControl instruction = true)
    (before after : Nat) (s t : State) (same : RegisterAgree before s t)
    (inputs : LiveBits.Included (Dead.effects instruction).1 before)
    (carry : ∀ bit, bit < 7 → after.testBit bit = true →
      (Dead.effects instruction).2.testBit bit = false → before.testBit bit = true) :
    RegisterAgree after (Arm64.exec instruction s) (Arm64.exec instruction t) := by
  cases instruction <;> simp only [vectorControl] at eligible <;> try contradiction
  case vecMovi d imm small =>
    rw [Lower.exec_movi,Lower.exec_movi]
    unfold execVecMovi
    apply RegisterAgree.advance
    exact same.writeV d _ _ rfl carry
  case vecCompare op d n m =>
    have left := LiveBits.vec_input before s t same.registers n (LiveBits.included_left _ _ _ inputs)
    have right : m.map s.readV = m.map t.readV := by
      cases m with
      | none => rfl
      | some r =>
        have sameR := LiveBits.vec_input before s t same.registers r (LiveBits.included_right _ _ _ inputs)
        exact congrArg some sameR
    rw [Lower.exec_compare,Lower.exec_compare]
    unfold execVecCompare
    apply RegisterAgree.advance
    apply same.writeV d _ _ _ carry
    cases m with
    | none => simp only [left]
    | some r =>
      have sameR : s.readV r = t.readV r := Option.some.inj right
      simp only [left,sameR]
  case vecLogical op d n m =>
    have left := LiveBits.vec_input before s t same.registers n (LiveBits.included_left _ _ _ inputs)
    have right := LiveBits.vec_input before s t same.registers m (LiveBits.included_right _ _ _ inputs)
    rw [Lower.exec_vecLogical,Lower.exec_vecLogical]
    unfold execVecLogical
    apply RegisterAgree.advance
    apply same.writeV d _ _ _ carry
    simp only [left,right]
  case vecShrn d n amount =>
    have read := LiveBits.vec_input before s t same.registers n inputs
    rw [Lower.exec_shrn,Lower.exec_shrn]
    unfold execVecShrn
    apply RegisterAgree.advance
    apply same.writeV d _ _ _ carry
    simp only [read]
  case vecToGP width bits d n index =>
    have read := LiveBits.vec_input before s t same.registers n inputs
    rw [Lower.exec_toGP,Lower.exec_toGP]
    unfold State.write
    have output := same.writeX d
      (((lane bits (s.readV n) index).setWidth width.bits).setWidth 64)
      (((lane bits (t.readV n) index).setWidth width.bits).setWidth 64) (by rw [read]) carry
    exact output.withPC (s.pc+4) (t.pc+4) (congrArg (·+4) same.pc)

theorem vector_actual (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (eligible : vectorControl (Dead.code i) = true)
    (s t : State) (same : RegisterAgree (Dead.live i) s t) :
    RegisterAgree (Dead.live j) (Arm64.exec (Dead.code i) s) (Arm64.exec (Dead.code i) t) := by
  apply vector_live (Dead.code i) eligible (Dead.live i) (Dead.live j) s t same (live_inputs i bound)
  intro bit hi wanted absent
  exact live_carried i j bound next bit hi wanted absent

#print axioms vector_actual
end SDscan.Split.Quote
