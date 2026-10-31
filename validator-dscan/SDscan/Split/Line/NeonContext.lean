import SDscan.Split.Line.Agreement

/-! [inferred] Unchanged vector instructions depend on their pre-state
operands even when their destinations alias those operands.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — carry existing identifier/quote NEON instructions through the line substitution.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def pureNeon : Instr → Bool
  | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. | .vecToGP .. => true
  | _ => false

theorem neon_agree (instruction : Instr) (eligible : pureNeon instruction = true)
    (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ beforeKeys)
    (carry : ∀ key ∈ afterKeys, key ∉ (effects instruction).2 → key ∈ beforeKeys) :
    Agree afterKeys (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  cases instruction with
  | vecMovi d value width =>
    change Agree afterKeys (execVecMovi source d value width) (execVecMovi target d value width)
    apply write_vector_agree beforeKeys afterKeys source target same d _ _ rfl
    intro key member absent
    exact carry key member (by simpa only [effects,List.mem_singleton] using absent)
  | vecCompare op d r m =>
    have first := read_vector_agree beforeKeys source target same r (inputs (vecKey r) (by simp [effects]))
    have second : ∀ q, m = some q → source.readV q = target.readV q := by
      intro q equal
      apply read_vector_agree beforeKeys source target same q
      exact inputs (vecKey q) (by simp [effects,equal])
    change Agree afterKeys (execVecCompare source op d r m) (execVecCompare target op d r m)
    unfold execVecCompare
    apply write_vector_agree beforeKeys afterKeys source target same d
    · cases m with
      | none => simp only [first]
      | some q => simp only [first,second q rfl]
    · intro key member absent
      exact carry key member (by simpa only [effects,List.mem_singleton] using absent)
  | vecLogical op d r m =>
    have first := read_vector_agree beforeKeys source target same r (inputs (vecKey r) (by simp [effects]))
    have second := read_vector_agree beforeKeys source target same m (inputs (vecKey m) (by simp [effects]))
    change Agree afterKeys (execVecLogical source op d r m) (execVecLogical target op d r m)
    unfold execVecLogical
    apply write_vector_agree beforeKeys afterKeys source target same d
    · simp only [first,second]
    · intro key member absent
      exact carry key member (by simpa only [effects,List.mem_singleton] using absent)
  | vecShrn d r amount =>
    have first := read_vector_agree beforeKeys source target same r (inputs (vecKey r) (by simp [effects]))
    change Agree afterKeys (execVecShrn source d r amount) (execVecShrn target d r amount)
    unfold execVecShrn
    apply write_vector_agree beforeKeys afterKeys source target same d
    · simp only [first]
    · intro key member absent
      exact carry key member (by simpa only [effects,List.mem_singleton] using absent)
  | vecToGP width bits d r index =>
    have first := read_vector_agree beforeKeys source target same r (inputs (vecKey r) (by simp [effects]))
    change Agree afterKeys
      (source.writeX d (((lane bits (source.readV r) index).setWidth width.bits).setWidth 64) false)
      (target.writeX d (((lane bits (target.readV r) index).setWidth width.bits).setWidth 64) false)
    apply write_gp_agree beforeKeys afterKeys source target same d
    · rw [first]
    · exact carry
  | _ => simp only [pureNeon] at eligible <;> contradiction

#print axioms neon_agree
end SDscan.Split.Line
