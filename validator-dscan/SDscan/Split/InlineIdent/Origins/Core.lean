import SDscan.Split.InlineIdent.Origins.StateFacts

/-! [inferred] Component lemmas for the semantic prefix-invariant interpreter.
-- @ref LLP 0002.003#34-producers — separate register weakening from memory framing.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

abbrev OriginRegistersHold (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State) : Prop :=
  facts.gp.size = 31 ∧ ∀ r : Fin 31, (facts.gp[r.val]?.getD {}).Holds a host (s.x r)

theorem origin_gp_holds (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginRegistersHold a host facts s) (r : Reg) :
    (originGP facts r).Holds a host (s.readX r) := by
  unfold originGP
  split
  · rename_i bound
    have actual : s.readX r = s.x ⟨r.toNat,bound⟩ := by simp [Arm64.State.readX,bound]
    rw [actual]
    exact holds.2 ⟨r.toNat,bound⟩
  · rename_i bound
    have zero : s.readX r = 0 := by simp [Arm64.State.readX,bound]
    rw [zero]
    exact origin_literal_holds a host 0 (by decide +kernel)

theorem origin_drop_alias_member (facts : OriginState) (written : Nat) (group : List Nat)
    (member : group ∈ (originDropAlias facts written).aliases) :
    ∃ original ∈ facts.aliases, ∀ r ∈ group, r ∈ original ∧ r ≠ written := by
  simp only [originDropAlias,List.mem_filterMap] at member
  obtain ⟨original,present,found⟩ := member
  split at found
  · cases found
    refine ⟨original,present,?_⟩
    intro r member
    have pair := List.mem_filter.mp member
    exact ⟨pair.1,bne_iff_ne.mp pair.2⟩
  · contradiction

theorem origin_write_gp_registers (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : Arm64.State) (holds : OriginRegistersHold a host facts s) (r : Reg) (fact : OriginFact)
    (value : fact.Holds a host (s.readX r)) : OriginRegistersHold a host (originWriteGP facts r fact) s := by
  unfold originWriteGP
  split
  · rename_i bound
    refine ⟨?_,?_⟩
    · simpa only [Array.size_set!,originDropAlias] using holds.1
    · intro q
      by_cases same : r.toNat = q.val
      · have within : r.toNat < facts.gp.size := by rw [holds.1]; exact bound
        simp only [Array.set!_eq_setIfInBounds]
        rw [same,Array.getElem?_setIfInBounds_self_of_lt (by rw [←same]; exact within),Option.getD_some]
        have read : s.readX r = s.x q := by
          simp only [Arm64.State.readX,bound,ite_true]
          exact congrArg s.x (Fin.ext same)
        exact read ▸ value
      · simp only [Array.set!_eq_setIfInBounds,Array.getElem?_setIfInBounds_ne same]
        exact holds.2 q
  · exact holds

#print axioms origin_write_gp_registers
end SDscan.Split.InlineIdent
