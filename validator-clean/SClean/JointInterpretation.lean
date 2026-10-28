import SClean.AssignmentInterpretation

/-!
[inferred] Joint rules share one interpretation environment for the source and
target. Ordinary, deleted-load, and aliasing-store rules compose actual ISA
semantics. A retained external load still needs a proved memory-read equality.
-- @ref LLP 0002.003#34-producers — compose generic local interpretations without granting producer memory facts.
-/
namespace SClean.JointInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Related (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) : Prop :=
  Represents tracked values.source environment frame source ∧ Represents tracked values.target environment frame target

def optional (instruction : Option Instr) (state : Arm64.State) : Arm64.State :=
  match instruction with | none => state | some instruction => Arm64.exec instruction state

theorem optional_represents (tracked : Nat → Prop) (instruction : Option Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State)
    (closed : ∀ candidate, candidate ∈ instruction.toList → OrdinaryInterpretation.Closed tracked candidate)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents tracked values environment frame state)
    (checked : Symbolic.optional instruction values = some next) :
    Represents tracked next environment frame (optional instruction state) := by
  cases instruction with
  | none => cases checked; exact holds
  | some instruction =>
    exact OrdinaryInterpretation.copy tracked instruction values next environment frame state (closed instruction (by simp)) frameBase nowrap holds checked

theorem ordinary (tracked : Nat → Prop) (sourceInstruction : Instr) (targetInstruction : Option Instr)
    (values next : Symbolic.Pair) (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (closedSource : OrdinaryInterpretation.Closed tracked sourceInstruction)
    (closedTarget : ∀ instruction ∈ targetInstruction.toList, OrdinaryInterpretation.Closed tracked instruction)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Related tracked values environment frame source target)
    (checked : Symbolic.pairedOrdinary sourceInstruction targetInstruction values = some next) :
    Related tracked next environment frame (Arm64.exec sourceInstruction source) (optional targetInstruction target) := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary sourceInstruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some sourceValues =>
    cases right : Symbolic.optional targetInstruction values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some targetValues =>
      simp only [left,right,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      subst next
      exact ⟨OrdinaryInterpretation.copy tracked sourceInstruction values.source sourceValues environment frame source closedSource sourceBase nowrap related.1 left,
        optional_represents tracked targetInstruction values.target targetValues environment frame target closedTarget targetBase nowrap related.2 right⟩

theorem load_deleted (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stableSource : Stability.Values index values.source) (stableTarget : Stability.Values index values.target)
    (frame : Addr) (source target : Arm64.State) (related : Related tracked values environment frame source target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q) :
    ∃ nextEnvironment, Related tracked ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),values.target⟩
      nextEnvironment frame (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) target := by
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  exact ⟨extend environment index new,
    LoadInterpretation.load tracked values.source environment index stableSource frame source related.1 size destination base offset scalar new rfl,
    LoadInterpretation.preserve tracked values.target environment index stableTarget frame target related.2 new⟩

theorem store (tracked : Nat → Prop) (values : Symbolic.Pair) (oldEnvironment : Environment) (index : Nat)
    (stableSource : Stability.Values index values.source) (stableTarget : Stability.Values index values.target)
    (after : List Nat) (frame : Addr) (source target : Arm64.State)
    (related : Related tracked values oldEnvironment frame source target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (sameAddress : source.x base = target.x base) (sameValue : source.x input = target.x input)
    (trackedAfter : ∀ q ∈ after, tracked q)
    (checked : after.all (fun q => if 100000 ≤ q then Symbolic.same (values.source q) (values.target q) else true) = true) :
    let left := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source
    let right := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target
    ∃ nextEnvironment, Related tracked
      ⟨StoreInterpretation.reset false index after values.source,StoreInterpretation.reset true index after values.target⟩
      nextEnvironment frame left right := by
  intro left right
  have before : ∀ q ∈ after, valid q = true → 100000 ≤ q →
      Interpretation.view frame source q = Interpretation.view frame target q := by
    intro q member allowed privateWord
    have names := List.all_eq_true.mp checked q member
    rw [if_pos privateWord] at names
    have terms : values.source q = values.target q := of_decide_eq_true names
    rw [←related.1 q (trackedAfter q member) allowed,←related.2 q (trackedAfter q member) allowed,terms]
  have equal : ∀ q ∈ after, valid q = true → 100000 ≤ q →
      Interpretation.view frame left q = Interpretation.view frame right q := by
    intro q member allowed privateWord
    exact StoreInterpretation.word_equal frame source target size input base offset scalar sameAddress sameValue q privateWord allowed (before q member allowed privateWord)
  have leftSmall : ∀ q, q < 100000 → Interpretation.view frame left q = Interpretation.view frame source q := by
    intro q bound
    dsimp only [left]
    rw [Recipe.store_offset source size input base offset scalar]
    exact StoreInterpretation.small_view frame source _ _ q bound
  have rightSmall : ∀ q, q < 100000 → Interpretation.view frame right q = Interpretation.view frame target q := by
    intro q bound
    dsimp only [right]
    rw [Recipe.store_offset target size input base offset scalar]
    exact StoreInterpretation.small_view frame target _ _ q bound
  exact ⟨extend oldEnvironment index (StoreInterpretation.environment frame left right),
    StoreInterpretation.represents tracked values.source oldEnvironment index after frame left right false source left
      stableSource related.1 leftSmall (fun _ _ _ _ => rfl) equal,
    StoreInterpretation.represents tracked values.target oldEnvironment index after frame left right true target right
      stableTarget related.2 rightSmall (fun _ _ _ _ => rfl) equal⟩

#print axioms ordinary
#print axioms load_deleted
#print axioms store
end SClean.JointInterpretation
