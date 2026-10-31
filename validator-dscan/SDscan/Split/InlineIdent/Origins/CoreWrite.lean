import SDscan.Split.InlineIdent.Origins.ControlCore

/-! [inferred] Strengthening an already-executed destination keeps the control core.
-- @ref LLP 0002.003#34-producers — refine only facts that hold of the actual output.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_write_gp_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (r : Reg) (fact : OriginFact)
    (value : fact.Holds a host (s.readX r)) : OriginCoreHolds a host (originWriteGP facts r fact) s := by
  refine ⟨origin_write_gp_registers a host facts s holds.1 r fact value,?_,?_,?_⟩
  · intro comparison found
    have same : (originWriteGP facts r fact).compare = facts.compare := by
      unfold originWriteGP
      split <;> rfl
    exact holds.2.1 comparison (same ▸ found)
  · intro register cond found
    have same : (originWriteGP facts r fact).truth = facts.truth := by
      unfold originWriteGP
      split <;> rfl
    exact holds.2.2.1 register cond (same ▸ found)
  · intro group member left leftMem right rightMem hl hr
    unfold originWriteGP at member
    split at member
    · obtain ⟨old,present,inside⟩ := origin_drop_alias_member facts r.toNat group member
      exact holds.2.2.2 old present left (inside left leftMem).1 right (inside right rightMem).1 hl hr
    · exact holds.2.2.2 group member left leftMem right rightMem hl hr

#print axioms origin_write_gp_core
end SDscan.Split.InlineIdent
