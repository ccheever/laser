import SDscan.Split.Quote.Available
import SDscan.Split.Vacuity

/-! [observed] A scalar permission, padding, and a cursor below an arbitrary
logical end do not suffice for the widened load. This refutes that local
shortcut; it is not a counterexample to QuoteRow or a reachable quote entry.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose the missing global logical-end invariant.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def paddingState : FragmentV1Machine.State := {
  Split.Vacuity.target 2 with machine := {
    (Split.Vacuity.target 2).machine with x := fun r =>
      if r.val = 11 then 63 else if r.val = 9 then 64
      else if r.val = 1 then Split.Vacuity.input.source else (Split.Vacuity.target 2).machine.x r } }

theorem padding_scalar_safe : FragmentV1Machine.AccessAllowed paddingState
    ⟨true,Split.Vacuity.input.source+63,1⟩ := by
  exact Contract.source_read (imageAt 2) Split.Vacuity.input _ _
    (Split.Vacuity.contract 2) (Split.Vacuity.machine 2) (Split.Vacuity.entry 2) 63 1 (by decide) (by decide)

theorem padding_q_unsafe : ¬ FragmentV1Machine.AccessAllowed paddingState
    ⟨true,Split.Vacuity.input.source+63,16⟩ := by
  intro permission
  obtain ⟨_nowrap,region,member,_regionWrap,lower,upper,_initialized⟩ := permission
  have checked : (entryRegions lexerS3 Split.Vacuity.input).all (fun region =>
      decide (¬ (region.base.toNat ≤ (Split.Vacuity.input.source+63).toNat ∧
        (Split.Vacuity.input.source+63).toNat+16 ≤ region.base.toNat+region.bytes))) = true := by decide +kernel
  have absent := of_decide_eq_true (List.all_eq_true.mp checked region member)
  exact absent ⟨lower,upper⟩

theorem padding_guard_insufficient :
    Split.Vacuity.input.n = 0 ∧ paddingState.machine.x 11 < paddingState.machine.x 9 ∧
    FragmentV1Machine.AccessAllowed paddingState ⟨true,Split.Vacuity.input.source+63,1⟩ ∧
    ¬ FragmentV1Machine.AccessAllowed paddingState ⟨true,Split.Vacuity.input.source+63,16⟩ := by
  exact ⟨rfl,by decide +kernel,padding_scalar_safe,padding_q_unsafe⟩

#print axioms padding_guard_insufficient
end SDscan.Split.Quote
