import SClean.Split.Memory.Cleanup.Invariant
import SClean.JointLoad
import SClean.JointStore
import SClean.JointControl
import SClean.JointADR
import SClean.StepCases

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] The local variants below retain the fixed pool interpretations in
addition to the existing two-sided scalar conclusion. Their load premises
still require actual read equality; a shared fresh name proves no read fact.
-- @ref LLP 0002.003#34-producers — preserve fixed pool names through fresh value environments.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem retained_load (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (leftPool rightPool : Addr) (bases : PoolValues.Bases environment leftPool rightPool)
    (stable : StepStability.Pair index values) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (reads : destination.val ∈ targetRow.out → LoadInterpretation.value source size base offset = LoadInterpretation.value target size base offset) :
    ∃ nextEnvironment, PoolValues.Bases nextEnvironment leftPool rightPool ∧ JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),Symbolic.update values.target destination.val (Symbolic.atom 2 index 0)⟩
      nextEnvironment frame (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source)
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) := by
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.load targetRow size destination base offset nonframe ordinary targetEffects
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  refine ⟨Interpretation.extend environment index new,PoolValues.extend _ _ _ _ _ bases,?_⟩
  have carriedSource : ∀ q, (q ∈ sourceRow.out ∨ q = 33) → q ≠ destination.val → q ∈ sourceRow.live ∨ q = 33 := by
    intro q member different
    exact member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr
  have carriedTarget : ∀ q, (q ∈ targetRow.out ∨ q = 33) → q ≠ destination.val → q ∈ targetRow.live ∨ q = 33 := by
    intro q member different
    exact member.elim (fun present => Or.inl (targetNeeds.2.1 q present different)) Or.inr
  constructor
  · exact LoadDemand.load _ _ values.source environment index stable.1 frame source related.1 size destination base offset scalar new carriedSource (fun _ => rfl)
  · apply LoadDemand.load _ _ values.target environment index stable.2 frame target related.2 size destination base offset scalar new carriedTarget
    intro member
    exact reads (member.resolve_right (by have := destination.isLt; omega))

theorem deleted_load (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (leftPool rightPool : Addr) (bases : PoolValues.Bases environment leftPool rightPool) (stable : StepStability.Pair index values)
    (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow none = true) :
    ∃ nextEnvironment, PoolValues.Bases nextEnvironment leftPool rightPool ∧ JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),values.target⟩ nextEnvironment frame
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) target := by
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetCarry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow targetDemand).2
  refine ⟨Interpretation.extend environment index new,PoolValues.extend _ _ _ _ _ bases,?_,?_⟩
  · apply LoadDemand.load (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index stable.1 frame source related.1 size destination base offset scalar new ?_ (fun _ => rfl)
    intro q member different
    exact member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr
  · apply LoadInterpretation.preserve (fun q => q ∈ targetRow.out ∨ q = 33) values.target environment index stable.2 frame target ?_ new
    intro q member allowed
    exact related.2 q (member.elim (fun present => Or.inl (targetCarry q present)) Or.inr) allowed

theorem aliasing_store (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (leftPool rightPool : Addr) (bases : PoolValues.Bases environment leftPool rightPool)
    (stable : StepStability.Pair index values) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (valueEqual : Symbolic.same (values.source input.val) (values.target input.val) = true)
    (shared : sourceRow.out.all (fun q => if 100000 ≤ q then Symbolic.same (values.source q) (values.target q) else true) = true) :
    let left := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source
    let right := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target
    ∃ nextEnvironment, PoolValues.Bases nextEnvironment leftPool rightPool ∧ JointRows.Related sourceRow.out targetRow.out
      ⟨StoreInterpretation.reset false index sourceRow.out values.source,StoreInterpretation.reset true index sourceRow.out values.target⟩
      nextEnvironment frame left right := by
  intro left right
  have sourceNeeds := UnknownDemand.store sourceRow size input base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.store targetRow size input base offset nonframe ordinary targetEffects
  have sameAddress := JointValues.register sourceRow.live targetRow.live values environment frame source target related base sourceNeeds.1 targetNeeds.1 addressEqual
  have sameValue := JointValues.register sourceRow.live targetRow.live values environment frame source target related input sourceNeeds.2.1 targetNeeds.2.1 valueEqual
  have equal : ∀ q ∈ sourceRow.out, q ∈ targetRow.out → valid q = true → 100000 ≤ q → view frame left q = view frame right q := by
    intro q sourceMember targetMember allowed privateWord
    have names := List.all_eq_true.mp shared q sourceMember
    rw [if_pos privateWord] at names
    have before := JointValues.location sourceRow.live targetRow.live values environment frame source target related q
      (sourceNeeds.2.2 q sourceMember) (targetNeeds.2.2 q targetMember) allowed names
    exact StoreInterpretation.word_equal frame source target size input base offset scalar sameAddress sameValue q privateWord allowed before
  have smallLeft : ∀ q, q < 100000 → view frame left q = view frame source q := by
    intro q bound
    dsimp only [left]
    rw [Recipe.store_offset source size input base offset scalar]
    exact StoreInterpretation.small_view frame source _ _ q bound
  have smallRight : ∀ q, q < 100000 → view frame right q = view frame target q := by
    intro q bound
    dsimp only [right]
    rw [Recipe.store_offset target size input base offset scalar]
    exact StoreInterpretation.small_view frame target _ _ q bound
  refine ⟨Interpretation.extend environment index (StoreInterpretation.environment frame left right),PoolValues.extend _ _ _ _ _ bases,?_,?_⟩
  · exact StoreDemand.represents (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index sourceRow.out frame left right false source left stable.1 related.1
      (fun q member _ => member.elim (fun present => Or.inl (sourceNeeds.2.2 q present)) Or.inr)
      smallLeft (fun _ _ _ _ => rfl) (by intro impossible; cases impossible)
  · apply StoreDemand.represents (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment index sourceRow.out frame left right true target right stable.2 related.2
      (fun q member _ => member.elim (fun present => Or.inl (targetNeeds.2.2 q present)) Or.inr)
      smallRight (fun _ _ _ _ => rfl)
    intro _ q sourceMember targetMember allowed privateWord
    have member : q ∈ targetRow.out := targetMember.resolve_right (by omega)
    exact equal q sourceMember member allowed privateWord

theorem ordinary_row (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (sourceInstruction : Instr) (targetInstruction : Option Instr) (values next : Symbolic.Pair)
    (leftPool rightPool frame : Addr) (source target : Arm64.State)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (meaning : Meaning frame leftPool rightPool sourceRow.live targetRow.live values source target)
    (sourceDemand : Demand.rowCheck sourceRow sourceInstruction = true)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow targetInstruction = true)
    (sourceData : sourceRow.out.all DataDemand.data = true) (targetData : targetRow.out.all DataDemand.data = true)
    (sourceLinks : ∀ load offset, sourceInstruction = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (targetLinks : ∀ candidate ∈ targetInstruction.toList, ∀ load offset,
      candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (sourceForm : PureForms.check sourceInstruction = true)
    (targetForm : ∀ candidate ∈ targetInstruction.toList, PureForms.check candidate = true)
    (checked : Symbolic.pairedOrdinary sourceInstruction targetInstruction values = some next) :
    Meaning frame leftPool rightPool sourceRow.out targetRow.out next
      (Arm64.exec sourceInstruction source) (JointInterpretation.optional targetInstruction target) := by
  obtain ⟨environment,bases,related⟩ := meaning
  exact ⟨environment,bases,JointRows.ordinary sourceRow targetRow nextDemand sourceInstruction targetInstruction values next
    environment frame source target sourceBase targetBase nowrap related sourceDemand targetDemand sourceData targetData
    sourceLinks targetLinks sourceForm targetForm checked⟩

theorem control_row (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair)
    (leftPool rightPool frame : Addr) (source target : Arm64.State)
    (meaning : Meaning frame leftPool rightPool sourceRow.live targetRow.live values source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow instruction)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow next = true)
    (sourceControl : ControlRows.NonCall instruction)
    (targetControl : ∀ candidate ∈ next.toList, ControlRows.NonCall candidate) :
    Meaning frame leftPool rightPool sourceRow.out targetRow.out values
      (Arm64.exec instruction source) (JointInterpretation.optional next target) := by
  obtain ⟨environment,bases,related⟩ := meaning
  exact ⟨environment,bases,JointControl.carried sourceRow targetRow nextDemand instruction next values environment frame source target
    related sourceEffects targetDemand sourceControl targetControl⟩

theorem call_row (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (index : Nat) (leftPool rightPool frame : Addr)
    (source target : Arm64.State) (sourceOffset targetOffset : Addr)
    (stable : StepStability.Pair index values)
    (meaning : Meaning frame leftPool rightPool sourceRow.live targetRow.live values source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.branch true sourceOffset))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow (some (.branch true targetOffset)) = true) :
    Meaning frame leftPool rightPool sourceRow.out targetRow.out
      ⟨Symbolic.update values.source 30 (Symbolic.atom 8 index 0),Symbolic.update values.target 30 (Symbolic.atom 9 index 0)⟩
      (Arm64.exec (.branch true sourceOffset) source) (Arm64.exec (.branch true targetOffset) target) := by
  obtain ⟨environment,bases,related⟩ := meaning
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
  let new : Environment := fun symbol => if symbol.kind = 8 then source.pc+4 else target.pc+4
  refine ⟨Interpretation.extend environment index new,PoolValues.extend _ _ _ _ _ bases,?_,?_⟩
  · apply PartialAssignment.call (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source _ frame source sourceOffset (Symbolic.atom 8 index 0)
      (LoadInterpretation.preserve _ _ _ _ stable.1 _ _ related.1 new)
    · intro q member _
      exact member.elim (fun present => Or.inl (ControlRows.carried sourceRow _ sourceEffects
        (ControlRows.call_definitions sourceRow sourceOffset sourceEffects) q present)) Or.inr
    · rw [new_eval environment index new 8 0 (by decide)]
      rfl
  · apply PartialAssignment.call (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target _ frame target targetOffset (Symbolic.atom 9 index 0)
      (LoadInterpretation.preserve _ _ _ _ stable.2 _ _ related.2 new)
    · intro q member _
      exact member.elim (fun present => Or.inl (ControlRows.carried _ _ targetEffects
        (ControlRows.call_definitions _ targetOffset targetEffects) q present)) Or.inr
    · rw [new_eval environment index new 9 0 (by decide)]
      rfl

theorem unknown_row (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values result : Symbolic.Pair) (index : Nat) (leftPool rightPool frame : Addr)
    (source target : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (stable : StepStability.Pair index values)
    (meaning : Meaning frame leftPool rightPool sourceRow.live targetRow.live values source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (next : Option Instr)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow next = true)
    (reads : next = some (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) →
      load = true → rt.val ∈ targetRow.out →
      LoadInterpretation.value source size rn offset = LoadInterpretation.value target size rn offset)
    (checked : Symbolic.step index sourceRow.out (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) next values = some result) :
    Meaning frame leftPool rightPool sourceRow.out targetRow.out result
      (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source)
      (JointInterpretation.optional next target) := by
  have notBase : Recipe.reg rn ≠ (6 : Reg) := by
    intro same
    exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat same)
  simp only [Symbolic.step,Recipe.reg_toNat] at checked
  rw [if_neg notBase,if_pos ⟨rt.isLt,rn.isLt,scalar⟩] at checked
  obtain ⟨environment,bases,related⟩ := meaning
  cases next with
  | none =>
    dsimp only at checked
    cases load with
    | false => simp only [Bool.false_eq_true,↓reduceIte] at checked; contradiction
    | true =>
      simp only [↓reduceIte] at checked
      cases checked
      exact deleted_load sourceRow targetRow nextDemand values environment index leftPool rightPool bases stable frame source target related
        size rt rn offset scalar nonframe ordinary sourceEffects targetDemand
  | some next =>
    dsimp only at checked
    split at checked
    · rename_i same
      subst next
      obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
      cases load with
      | true =>
        simp only [↓reduceIte] at checked
        split at checked
        · cases checked
          exact retained_load sourceRow (TargetEffects.row sourceRow targetRow effect) values environment index leftPool rightPool bases stable
            frame source target related size rt rn offset scalar nonframe ordinary sourceEffects targetEffects (reads rfl rfl)
        · contradiction
      | false =>
        simp only [Bool.false_eq_true,↓reduceIte] at checked
        split at checked
        · rename_i shared
          simp only [Bool.and_eq_true] at shared
          cases checked
          exact aliasing_store sourceRow (TargetEffects.row sourceRow targetRow effect) values environment index leftPool rightPool bases stable
            frame source target related size rt rn offset scalar nonframe ordinary sourceEffects targetEffects shared.1.1 shared.1.2 shared.2
        · contradiction
    · contradiction

#print axioms retained_load
#print axioms deleted_load
#print axioms aliasing_store
#print axioms call_row
#print axioms unknown_row
end SClean.Split.Memory.Cleanup
