import STune.Split.Safety.MemoryFacts
import STune.Split.Safety.ValueSteps

/-! [inferred] Extract semantic obligations from a successful concrete replay
step. Address equality here is only syntactic; the next modules discharge its
actual machine interpretation and both meanings of every demanded load.
-- @ref LLP 0002.003#34-producers — consume exact width, address and store-payload checks.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

abbrev privatePayloadDead (size : Size) (base : Reg) (mode : Address)
    (otherBase : Reg) (otherMode : Address) (memoryOut : List Nat) : Bool :=
  match size,base,mode,otherBase,otherMode with
  | .x,6,.offset offset,6,.offset other => decide (offset = other ∧ offset.toNat ∉ memoryOut)
  | _,_,_,_,_ => false

structure MemoryCheck (cursor : Cursor) (values result : Replay.Pair)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (otherLoad : Bool) (otherSize : Size) (otherRt otherRn : Reg) (otherMode : Address) : Prop where
  loadEqual : load = otherLoad
  sizeEqual : size = otherSize
  address : ∃ term, Symbolic.address rn mode values.source = some term ∧ Symbolic.address otherRn otherMode values.target = some term
  loaded : load = true → result =
    ⟨Replay.update values.source rt.toNat (if rt.toNat = 30 then zero else Replay.atom 2 cursor.index 0),
     Replay.update values.target otherRt.toNat (if rt.toNat = 30 then zero else Replay.atom 2 cursor.index 0)⟩
  stored : load = false → result = values ∧
    (rt.toNat = 30 ∧ otherRt.toNat = 30 ∨
     privatePayloadDead size rn mode otherRn otherMode cursor.demand.memoryOut = true ∨
     SClean.Expressions.read values.source rt = SClean.Expressions.read values.target otherRt)

theorem checked_choice {α : Type} {condition : Prop} [Decidable condition]
    (value result : α) (checked : (if condition then some value else none) = some result) :
    condition ∧ result = value := by
  by_cases accepted : condition
  · rw [if_pos accepted] at checked
    exact ⟨accepted,(Option.some.inj checked).symm⟩
  · rw [if_neg accepted] at checked
    contradiction

theorem memory_checked (cursor : Cursor) (values result : Replay.Pair)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (otherLoad : Bool) (otherSize : Size) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn mode))
    (selected : Local.targetOption cursor.index = some (.memory otherLoad otherSize otherRt otherRn otherMode))
    (checked : Replay.step cursor.block.context cursor.index values = some result) :
    MemoryCheck cursor values result load size rt rn mode otherLoad otherSize otherRt otherRn otherMode := by
  unfold Replay.step at checked
  rw [actual,selected] at checked
  dsimp only at checked
  split at checked
  · contradiction
  · rename_i compatible
    have same : load = otherLoad ∧ size = otherSize := by
      simpa only [Bool.or_eq_true,bne_iff_ne,not_or,Decidable.not_not] using compatible
    obtain ⟨rfl,rfl⟩ := same
    cases left : Symbolic.address rn mode values.source with
    | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
    | some first =>
      cases right : Symbolic.address otherRn otherMode values.target with
      | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
      | some second =>
        simp only [left,right,Bind.bind,Option.bind] at checked
        split at checked
        · contradiction
        · rename_i equal
          have sameTerm : first = second := by simpa only [bne_iff_ne,Decidable.not_not] using equal
          subst second
          refine ⟨rfl,rfl,⟨first,left,right⟩,?_,?_⟩
          · intro trueLoad
            subst load
            simp only [↓reduceIte,Option.some.injEq] at checked
            exact checked.symm
          · intro falseLoad
            subst load
            simp only [Bool.false_eq_true,↓reduceIte] at checked
            obtain ⟨payload,equal⟩ := checked_choice values result checked
            refine ⟨equal,?_⟩
            rcases payload with saved | dead | same
            · exact Or.inl saved
            · apply Or.inr
              apply Or.inl
              unfold privatePayloadDead
              split at dead <;> simp_all [Cursor.demand]
              exact dead.1 ▸ dead.2
            · exact Or.inr (Or.inr same)

theorem source_memory_offset (cursor : Cursor) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn mode)) : ∃ offset, mode = .offset offset := by
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  unfold Forms.site at checked
  rw [actual] at checked
  cases mode with
  | offset offset => exact ⟨offset,rfl⟩
  | reg _ _ _ | pre _ | post _ => simp only [Bool.and_false,Bool.false_eq_true] at checked

theorem memory_address (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (run : Run) (source target : FragmentV1Machine.State)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn mode))
    (selected : Local.targetOption cursor.index = some (.memory load size otherRt otherRn otherMode))
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (terms : ∃ term, Symbolic.address rn mode values.source = some term ∧ Symbolic.address otherRn otherMode values.target = some term) :
    (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine otherRn otherMode).1 := by
  obtain ⟨term,first,second⟩ := terms
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [selected] at targetLive
  have firstMeaning := meaning_address rn mode _ values.source term environment run.a.frames source.machine left
    (address_live load size rt rn mode _ _ _ _ sourceLive) first
  have secondMeaning := meaning_address otherRn otherMode _ values.target term environment run.a.frames target.machine right
    (address_live load size otherRt otherRn otherMode _ _ _ _ targetLive) second
  exact firstMeaning.symm.trans secondMeaning

end STune.Split.Safety
