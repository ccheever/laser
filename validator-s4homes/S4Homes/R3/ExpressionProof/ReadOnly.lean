import S4Homes.R3.ExpressionProof.Configured
import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.CompactSafety
import Validator.Lower.FragmentV1.LinearPaths
import Validator.Lower.FragmentV1.RecipeSyntax

/-!
[observed] Adapted from `Simulation/Expressions/ReadOnly.lean`; S3 remains unchanged.
[inferred] Expression recipes use x0, x1, x16 and x17 as scratch. A recipe
that preserves memory, initialization and the remaining architectural state
preserves the source relation, independently of its internal PC.
-- @ref LLP 0002.003#34-producers — compose local expression recipes against the runtime relation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1
open FragmentV1Alloc

/-- Read-only expression steps preserve all fields, including suspended
caller aliases and the raw-entry snapshot. Only the PC is existentially hidden. -/
theorem dataRel_readOnly (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ha : AllocationValid p image.allocation)
    (h : DataRel p image a ir s)
    (hm : t.machine.mem = s.machine.mem) (hi : t.initialized = s.initialized)
    (he : t.entry = s.entry) (hsp : t.machine.sp = s.machine.sp)
    (hv : t.machine.v = s.machine.v)
    (hr : ∀ r : Fin 31, r ≠ 0 → r ≠ 1 → r ≠ 16 → r ≠ 17 →
      t.machine.x r = s.machine.x r) : DataRel p image a ir t := by
  obtain ⟨pc, h⟩ := h
  have regs (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
      (home : Home) (hh : home ∈ layout.homes) (r : Fin 31) (he : home.register = some r) :
      (withPC t pc).machine.x r = (withPC s pc).machine.x r := by
    have bounds := ((ha.2.2.1 layout hl).2.2.2.2.2.2.2.2.1 home hh r he).1
    apply hr r
    · intro eq; subst r
      change (9 ≤ 0 ∧ 0 ≤ 15 ∨ 19 ≤ 0 ∧ 0 ≤ 28) at bounds
      omega
    · intro eq; subst r
      change (9 ≤ 1 ∧ 1 ≤ 15 ∨ 19 ≤ 1 ∧ 1 ≤ 28) at bounds
      omega
    · intro eq; subst r
      change (9 ≤ 16 ∧ 16 ≤ 15 ∨ 19 ≤ 16 ∧ 16 ≤ 28) at bounds
      omega
    · intro eq; subst r
      change (9 ≤ 17 ∧ 17 ≤ 15 ∨ 19 ≤ 17 ∧ 17 ≤ 28) at bounds
      omega
  exact R3.dataRel_readOnly p image a ir (withPC s pc) t h hm hi he
    (fun layout hl home hh r he => regs layout hl home hh r he)
    (hr 6 (by decide) (by decide) (by decide) (by decide)) hsp
    ⟨hr 18 (by decide) (by decide) (by decide) (by decide),
      hr 29 (by decide) (by decide) (by decide) (by decide),
      fun r _ _ => congrFun hv r⟩

#print axioms dataRel_readOnly
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
