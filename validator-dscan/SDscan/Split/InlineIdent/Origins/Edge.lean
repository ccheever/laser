import SDscan.Split.InlineIdent.Origins.Condition

/-! [inferred] Refinements along actual branch decisions preserve origin facts.
-- @ref LLP 0002.003#34-producers — impossible-edge pruning uses actual register values.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_literal_current (a : EntryInput) (host value : Addr) (number : Nat) (bound : number < 2^64)
    (equal : value = BitVec.ofNat 64 number) : (originLiteral number).Holds a host value := by
  rw [equal]
  exact origin_literal_holds a host number bound

theorem origin_cond_edge_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (cond : BitVec 4) (offset : Addr) (taken : Bool)
    (condition : Arm64.condition s.flags cond = taken) :
    OriginCoreHolds a host (originEdge (.branchCond cond offset) taken facts) s := by
  have narrowed := origin_condition_core a host facts s holds cond taken condition
  rw [originEdge.eq_1]
  cases found : facts.truth with
  | none => exact narrowed
  | some pair =>
    obtain ⟨r,predicate⟩ := pair
    simp only [found]
    split
    · rename_i same
      have equal : cond = predicate := eq_of_beq same
      split
      · rename_i bound
        apply origin_set_operand_core a host _ s narrowed (.reg ⟨r.toNat,bound⟩) _
        have actual := holds.2.2.1 r predicate found
        rw [←equal,condition] at actual
        have read : s.readX r = s.x ⟨r.toNat,bound⟩ := by simp [Arm64.State.readX,bound]
        cases taken
        · apply origin_literal_current a host _ 1 (by decide)
          change s.x ⟨r.toNat,bound⟩ = 1
          exact read.symm.trans actual
        · apply origin_literal_current a host _ 0 (by decide)
          change s.x ⟨r.toNat,bound⟩ = 0
          exact read.symm.trans actual
      · exact narrowed
    · exact narrowed

theorem origin_nonzero_fact (a : EntryInput) (host value : Addr) (fact : OriginFact)
    (holds : fact.Holds a host value) (nonzero : value ≠ 0) :
    OriginFact.Holds a host {fact with lower := max 1 fact.lower} value := by
  refine ⟨holds.1,?_,holds.2.2⟩
  change max 1 fact.lower ≤ value.toNat
  have nonzeroNat : value.toNat ≠ 0 := by intro same; exact nonzero (BitVec.eq_of_toNat_eq same)
  have lower := holds.2.1
  omega

theorem origin_compare_refine_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (nonzero : Bool) (r : Reg) (taken : Bool)
    (condition : ((s.readX r != 0) == nonzero) = taken) :
    OriginCoreHolds a host
      (if taken == nonzero then
        if bound : r.toNat < 31 then originSetOperand facts (.reg ⟨r.toNat,bound⟩)
          {(originGP facts r) with lower := max 1 (originGP facts r).lower} else facts
       else if bound : r.toNat < 31 then originSetOperand facts (.reg ⟨r.toNat,bound⟩) (originLiteral 0) else facts) s := by
  split
  · rename_i matched
    split
    · rename_i bound
      apply origin_set_operand_core a host facts s holds (.reg ⟨r.toNat,bound⟩) _
      have different : s.readX r ≠ 0 := by
        intro zero
        rw [zero] at condition
        cases nonzero <;> cases taken <;> simp_all
      have read : s.readX r = s.x ⟨r.toNat,bound⟩ := by simp [Arm64.State.readX,bound]
      change OriginFact.Holds a host _ (s.x ⟨r.toNat,bound⟩)
      rw [←read]
      exact origin_nonzero_fact a host _ _ (origin_gp_holds a host facts s holds.1 r) different
    · exact holds
  · rename_i unmatched
    split
    · rename_i bound
      apply origin_set_operand_core a host facts s holds (.reg ⟨r.toNat,bound⟩) _
      have zero : s.readX r = 0 := by
        by_cases zero : s.readX r = 0
        · exact zero
        · cases nonzero <;> cases taken <;> simp_all
      apply origin_literal_current a host _ 0 (by decide)
      change s.x ⟨r.toNat,bound⟩ = 0
      simpa only [Arm64.State.readX,bound,↓reduceDIte] using zero
    · exact holds

theorem origin_compare_edge_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (nonzero : Bool) (r : Reg) (offset : Addr) (taken : Bool)
    (condition : ((s.readX r != 0) == nonzero) = taken) :
    OriginCoreHolds a host (originEdge (.compareBranch .x64 nonzero r offset) taken facts) s := by
  let refined := if taken == nonzero then
      if bound : r.toNat < 31 then originSetOperand facts (.reg ⟨r.toNat,bound⟩)
        {(originGP facts r) with lower := max 1 (originGP facts r).lower} else facts
    else if bound : r.toNat < 31 then originSetOperand facts (.reg ⟨r.toNat,bound⟩) (originLiteral 0) else facts
  have current : OriginCoreHolds a host refined s := origin_compare_refine_core a host facts s holds nonzero r taken condition
  rw [originEdge.eq_2]
  change OriginCoreHolds a host (match facts.truth with
    | some (value,cond) => if r == value then originCondition cond (taken != nonzero) refined else refined
    | none => refined) s
  cases found : facts.truth with
  | none => exact current
  | some pair =>
    obtain ⟨value,cond⟩ := pair
    simp only [found]
    split
    · rename_i same
      have equal : r = value := eq_of_beq same
      subst value
      have truth := holds.2.2.1 r cond found
      have actual : Arm64.condition s.flags cond = (taken != nonzero) := by
        cases predicate : Arm64.condition s.flags cond <;> rw [predicate] at truth
        all_goals cases nonzero <;> cases taken <;> simp_all
      exact origin_condition_core a host refined s current cond _ actual
    · exact current

theorem origin_compare_possible (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (nonzero : Bool) (r : Reg) (offset : Addr) (taken : Bool)
    (condition : ((s.readX r != 0) == nonzero) = taken) :
    originEdgePossible (.compareBranch .x64 nonzero r offset) taken facts = true := by
  have value := origin_gp_holds a host facts s holds.1 r
  cases found : (originGP facts r).exact with
  | none => simp only [originEdgePossible,found]
  | some atom =>
    simp only [originEdgePossible,found]
    cases atom <;> try rfl
    rename_i number
    have equal : s.readX r = BitVec.ofNat 64 number := value.1 (.literal number) found
    simp only [originEdgePossible,found]
    rw [←equal,condition]
    simp

#print axioms origin_compare_edge_core
#print axioms origin_compare_possible

#print axioms origin_cond_edge_core
#print axioms origin_compare_refine_core
end SDscan.Split.InlineIdent
