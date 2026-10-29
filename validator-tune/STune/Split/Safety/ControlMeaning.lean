import STune.Split.Safety.ControlAlgebra
import STune.Split.Safety.GuardMeaning

/-! [inferred] Control words preserve ordinary scalar data. BL's link write
is outside the scalar live set and is interpreted separately as a code origin.
-- @ref LLP 0002.003#34-producers — retain only address-support data through real control instructions.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

inductive ControlForm : Instr → Prop where
  | call (offset) : ControlForm (.branch true offset)
  | jump (offset) : ControlForm (.branch false offset)
  | flags (condition offset) : ControlForm (.branchCond condition offset)
  | compare (width nonzero register offset) : ControlForm (.compareBranch width nonzero register offset)
  | test (nonzero register bit offset) : ControlForm (.testBranch nonzero register bit offset)
  | returned : ControlForm (.branchReg 30 true)

def controlValues (instruction : Instr) (values : Nat → Term) : Nat → Term :=
  if SPromote.Static.isCall instruction then Replay.update values 30 zero else values

theorem control_view (frame : Addr) (state : Arm64.State) (instruction : Instr) (form : ControlForm instruction)
    (q : Nat) (different : q ≠ 30) :
    SClean.Interpretation.view frame (Arm64.exec instruction state) q = SClean.Interpretation.view frame state q := by
  cases form with
  | call offset =>
    unfold SClean.Interpretation.view SPromote.WordView.view
    by_cases stack : q = 33
    · simp [stack,Arm64.exec,Arm64.State.writeX]
    · simp only [stack,↓reduceIte]
      by_cases physical : q < 31
      · simp [physical,different,Arm64.exec,Arm64.State.writeX,show (⟨q,physical⟩ : Fin 31) ≠ 30 from by intro equal; exact different (congrArg Fin.val equal)]
      · simp [physical,Arm64.exec,Arm64.State.writeX]
  | _ => rfl

theorem control_carry (instruction : Instr) (form : ControlForm instruction) (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some instruction) live out memoryLive memoryOut = true) : ∀ q ∈ out, q ∈ live := by
  cases form
  all_goals first | exact subset_sound _ _ checked | exact subset_sound _ _ (Bool.and_eq_true_iff.mp checked).1

theorem control_meaning (instruction : Instr) (form : ControlForm instruction) (live out : List Nat)
    (values : Nat → Term) (environment : Variable → Addr) (frame : Addr) (state : Arm64.State)
    (holds : Meaning live values environment frame state) (bounded : RegisterBounds out)
    (carry : ∀ q ∈ out, q ∈ live) :
    Meaning out (controlValues instruction values) environment frame (Arm64.exec instruction state) := by
  intro q member allowed
  have different : q ≠ 30 := member.elim (fun present => (bounded q present).2.1) (fun equal => by omega)
  rw [control_view frame state instruction form q different]
  have value : controlValues instruction values q = values q := by
    unfold controlValues
    split
    · exact if_neg different
    · rfl
  rw [value]
  exact holds q (member.elim (fun present => Or.inl (carry q present)) Or.inr) allowed

theorem row_control (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State) (instruction other : Instr)
    (sourceForm : ControlForm instruction) (targetForm : ControlForm other)
    (actual : Local.sourceOption cursor.index = some instruction)
    (selected : Local.targetOption cursor.index = some other)
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (bases : Bases run.a environment) (heap : Heap run cursor.demand.memoryLive source target)
    (afterOrigins : AfterOrigins run cursor (targetStep cursor target))
    (pcs : ∀ next : Nat × Nat, next ∈ cursor.row.successors → next.2 < 8985 →
      (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2) →
      PC run next.2 (targetStep cursor target)) :
    RawResult run cursor ⟨controlValues instruction values.source,controlValues other values.target⟩ source target := by
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [selected] at targetLive
  have memory := cursor.memory_live
  rw [actual] at memory
  have memoryCheck : Live.memory (some instruction) cursor.demand.memoryLive cursor.demand.memoryOut =
      Live.subset cursor.demand.memoryOut cursor.demand.memoryLive := by cases sourceForm <;> rfl
  rw [memoryCheck] at memory
  refine ⟨?_,⟨environment,?_,?_,bases⟩,
    heap_no_stores run _ _ source target (Local.sourceOption cursor.index) (Local.targetOption cursor.index) heap
      (subset_sound _ _ memory) ?_ ?_
      (source_base run cursor.index cursor.bounds.2.2 source heap.sourceBase)
      (target_base run cursor.index cursor.bounds.2.2 target heap.targetBase),afterOrigins,pcs⟩
  · rw [selected]
    intro candidate member event eventMember
    cases List.mem_singleton.mp member
    have empty : Lower.accesses other target.machine = [] := by cases targetForm <;> rfl
    rw [empty] at eventMember
    cases eventMember
  · rw [sourceStep,actual]
    exact control_meaning instruction sourceForm _ _ values.source environment run.a.frames source.machine left cursor.source_out_bounds
      (control_carry instruction sourceForm _ _ _ _ sourceLive)
  · rw [targetStep,selected]
    exact control_meaning other targetForm _ _ values.target environment run.a.frames target.machine right cursor.target_out_bounds
      (control_carry other targetForm _ _ _ _ targetLive)
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    cases sourceForm <;> rfl
  · intro candidate member
    rw [selected] at member
    cases List.mem_singleton.mp member
    cases targetForm <;> rfl

end STune.Split.Safety
