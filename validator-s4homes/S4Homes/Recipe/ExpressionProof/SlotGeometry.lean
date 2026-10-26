import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Inputs

import S4Homes.R3.ExpressionProof.SlotGeometry
/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/SlotGeometry.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Checked slot separation is lifted from natural offsets to actual
nonwrapping frame byte addresses. Temporary slots are separated from permanent
homes/descriptors/results/LR, older temporaries and the host-save header.
-- @ref LLP 0002.003#34-producers — evaluation spills cannot change observable runtime storage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem allocation_home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (home : Home) (hh : home ∈ layout.homes) : home.ty ≠ .lane128 := by
  have hm : layout.function ∈ p.functions.map (·.name) := by
    rw [← h.allocation.1]
    exact List.mem_map.mpr ⟨layout,hl,rfl⟩
  obtain ⟨fn,hfn,hname⟩ := List.mem_map.mp hm
  have hf := (h.allocation.2.2.1 layout hl).2.2.2.2.2.2.2.1 fn hfn hname
  obtain ⟨decl,hd,_,htype⟩ := (hf.2.2.1 home hh).2.1
  have hnone := List.any_eq_false.mp (Recipe.CompilerFacts.compiled_shape p candidate image h.compiled).2 fn hfn
  have hdnone : ¬ (decl.ty == .lane128) = true := List.any_eq_false.mp (Bool.eq_false_iff.mpr hnone) decl hd
  intro he
  rw [← htype,he] at hdnone
  exact hdnone rfl

#print axioms allocation_home_scalar
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
