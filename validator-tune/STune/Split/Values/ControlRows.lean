import STune.Split.Values.Fields

/-!
[inferred] Branches preserve ordinary data; BL assigns a separately related
return origin. Branch selection and mapped next PCs are proved separately.
-- @ref LLP 0002.003#34-producers — preserve actual scalar and memory meanings across control instructions.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem control_frame (instruction : Instr) (state : FragmentV1Machine.State)
    (supported : SClean.RegisterControl.supported instruction = true) :
    (∀ address, (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address) ∧
      (Word.exec instruction state).machine.x 30 = state.machine.x 30 := by
  have empty : Arm64.Conformance.stores instruction state.machine = [] := by
    cases instruction <;> simp only [SClean.RegisterControl.supported] at supported <;> try contradiction
    case branch link offset => cases link <;> first | rfl | contradiction
    all_goals rfl
  refine ⟨no_store_frame instruction state empty,?_⟩
  cases instruction <;> simp only [SClean.RegisterControl.supported] at supported <;> try contradiction
  case branch link offset => cases link <;> first | rfl | contradiction
  all_goals rfl

theorem control_row (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (instruction : Instr) (next : Option Instr)
    (sourceControl : SClean.RegisterControl.supported instruction = true)
    (targetControl : ∀ candidate ∈ next.toList, SClean.RegisterControl.supported candidate = true) :
    Meaning run.a.imageBase values (Word.exec instruction source).machine (optional next target).machine ∧
      DataAfter run (Word.exec instruction source) (optional next target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have first := control_frame instruction source sourceControl
  cases next with
  | none =>
    refine ⟨⟨environment,based,adrs,control_holds values.source environment source.machine left instruction sourceControl,right⟩,?_⟩
    apply frame_fields run index source target _ target pair first.1 (fun _ => ⟨rfl,rfl⟩)
    rw [first.2]
    exact pair.link
  | some candidate =>
    have supported := targetControl candidate (by simp)
    have second := control_frame candidate target supported
    refine ⟨⟨environment,based,adrs,control_holds values.source environment source.machine left instruction sourceControl,
      control_holds values.target environment target.machine right candidate supported⟩,?_⟩
    apply frame_fields run index source target _ _ pair first.1 second.1
    rw [first.2,second.2]
    exact pair.link

theorem call_row (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (bound : index < 6027) (kept : Certificate.kept index = true) (leftOffset rightOffset : Addr) :
    Meaning run.a.imageBase
      ⟨Replay.update values.source 30 (Replay.atom 8 index 30),Replay.update values.target 30 (Replay.atom 8 index 30)⟩
      (Word.exec (.branch true leftOffset) source).machine (Word.exec (.branch true rightOffset) target).machine ∧
    DataAfter run (Word.exec (.branch true leftOffset) source) (Word.exec (.branch true rightOffset) target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  refine ⟨⟨environment,based,adrs,call_holds values.source environment source.machine left leftOffset _,
    call_holds values.target environment target.machine right rightOffset _⟩,?_⟩
  apply frame_fields run index source target _ _ pair (no_store_frame _ source rfl) (no_store_frame _ target rfl)
  change Links.Tagged run.a.imageBase (run.target.machine.x 30) (source.machine.pc+4) (target.machine.pc+4)
  exact Links.call_tagged run.a.imageBase (run.target.machine.x 30) source.machine target.machine index bound kept pair.sourcePC pair.targetPC

#print axioms control_row
#print axioms call_row
end STune.Split.Values
