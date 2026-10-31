import SDscan.Split.InlineIdent.Origins.ControlCore

/-! [inferred] Refining a current operand also refines its known register aliases.
-- @ref LLP 0002.003#34-producers — the meet preserves every earlier true fact.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_array_set_holds (a : EntryInput) (host : Addr) (s : Arm64.State) (gp : Array OriginFact)
    (size : gp.size = 31) (holds : ∀ r : Fin 31, (gp[r.val]?.getD {}).Holds a host (s.x r))
    (key : Nat) (bound : key < 31) (fact : OriginFact) (value : fact.Holds a host (s.x ⟨key,bound⟩)) :
    ∀ r : Fin 31, ((gp.set! key fact)[r.val]?.getD {}).Holds a host (s.x r) := by
  intro r
  rw [Array.set!_eq_setIfInBounds]
  by_cases same : key = r.val
  · rw [same,Array.getElem?_setIfInBounds_self_of_lt (by rw [size]; exact r.isLt),Option.getD_some]
    have equal : (⟨key,bound⟩ : Fin 31) = r := Fin.ext same
    exact equal ▸ value
  · rw [Array.getElem?_setIfInBounds_ne same]
    exact holds r

theorem origin_fold_meet_holds (a : EntryInput) (host : Addr) (s : Arm64.State) (gp : Array OriginFact)
    (size : gp.size = 31) (holds : ∀ r : Fin 31, (gp[r.val]?.getD {}).Holds a host (s.x r))
    (keys : List Nat) (fact : OriginFact)
    (values : ∀ key ∈ keys, ∀ bound : key < 31, fact.Holds a host (s.x ⟨key,bound⟩)) :
    let next := keys.foldl (fun gp key => gp.set! key (originMeetFact (gp[key]?.getD {}) fact)) gp
    next.size = 31 ∧ ∀ r : Fin 31, (next[r.val]?.getD {}).Holds a host (s.x r) := by
  induction keys generalizing gp with
  | nil => exact ⟨size,holds⟩
  | cons key rest ih =>
    rw [List.foldl_cons]
    apply ih
    · rw [Array.size_set!,size]
    · by_cases bound : key < 31
      · exact origin_array_set_holds a host s gp size holds key bound _
          (origin_meet_holds a host _ _ fact (holds ⟨key,bound⟩) (values key (List.mem_cons_self ..) bound))
      · have outside : ¬key < gp.size := by rw [size]; exact bound
        simpa [Array.set!_eq_setIfInBounds,Array.setIfInBounds,outside] using holds
    · intro other member bound
      exact values other (List.mem_cons_of_mem key member) bound

theorem origin_related_aliases (facts : OriginState) (s : Arm64.State) (aliases : OriginAliasesHold facts s)
    (r : Fin 31) :
    ∀ key ∈ (facts.aliases.find? (fun group => group.contains r.val)).getD [r.val],
      ∀ bound : key < 31, s.x ⟨key,bound⟩ = s.x r := by
  cases found : facts.aliases.find? (fun group => group.contains r.val) with
  | none =>
    simp only [Option.getD_none,List.mem_singleton]
    intro key equal
    subst key
    intro bound
    rfl
  | some group =>
    simp only [Option.getD_some]
    have member := List.mem_of_find?_eq_some found
    have rMember : r.val ∈ group := List.contains_iff_mem.mp
      (@List.find?_some (List Nat) (fun group => group.contains r.val) group _ found)
    intro key present bound
    exact aliases group member key present r.val rMember bound r.isLt

theorem origin_set_operand_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (operand : OriginOperand) (fact : OriginFact)
    (value : fact.Holds a host (operand.value s)) :
    OriginCoreHolds a host (originSetOperand facts operand fact) s := by
  cases operand with
  | literal literal => exact holds
  | reg r =>
    have registers := origin_fold_meet_holds a host s facts.gp holds.1.1 holds.1.2
      ((facts.aliases.find? (fun group => group.contains r.val)).getD [r.val]) fact (by
        intro key member bound
        rw [origin_related_aliases facts s holds.2.2.2 r key member bound]
        exact value)
    exact ⟨registers,holds.2⟩

#print axioms origin_set_operand_core
end SDscan.Split.InlineIdent
