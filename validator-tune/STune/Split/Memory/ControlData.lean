import STune.Split.Memory.ControlShape
import STune.Split.Memory.Frames
import STune.Split.Memory.GuardSound

/-!
[inferred] Non-calling control instructions preserve ordinary interpretations;
calls change only the separately interpreted link register.
-- @ref LLP 0002.003#34-producers — keep actual branch state in the independent memory induction.
-/
namespace STune.Split.Memory.ControlData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def passive : Instr → Bool
  | .branch false _ | .branchReg .. | .branchCond .. | .compareBranch .. => true
  | _ => false

def conditional : Instr → Bool
  | .branchCond .. | .compareBranch .x64 .. => true
  | _ => false

def predicate (instruction : Instr) (state : Arm64.State) : Bool :=
  match instruction with
  | .branchCond condition _ => Arm64.condition state.flags condition
  | .compareBranch .x64 nonzero register _ => ((state.read .x64 register != 0) == nonzero)
  | _ => false

theorem passive_view (instruction : Instr) (state : Arm64.State) (frame : Addr) (q : Nat)
    (small : q < 34) (allowed : passive instruction = true) :
    SClean.Interpretation.view frame (Arm64.exec instruction state) q = SClean.Interpretation.view frame state q := by
  cases instruction <;> simp only [passive] at allowed <;> try contradiction
  case branch link offset => cases link <;> first | contradiction | exact SClean.StoreInterpretation.small_view frame state state.mem _ q (by omega)
  all_goals exact SClean.StoreInterpretation.small_view frame state state.mem _ q (by omega)

theorem passive_meaning (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : ScalarMeaning.Represents values environment frame state) (instruction : Instr) (allowed : passive instruction = true) :
    ScalarMeaning.Represents values environment frame (Arm64.exec instruction state) := by
  intro q data valid
  rw [passive_view instruction state frame q (ScalarMeaning.small q data) allowed]
  exact holds q data valid

theorem passive_empty (instruction : Instr) (state : Arm64.State) (allowed : passive instruction = true) :
    Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> simp only [passive] at allowed <;> first | contradiction | rfl

theorem passive_link (instruction : Instr) (state : Arm64.State) (allowed : passive instruction = true) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
  cases instruction <;> simp only [passive] at allowed <;> try contradiction
  case branch link offset => cases link <;> first | contradiction | rfl
  all_goals rfl

theorem passive_pair (run : Run) (source target : FragmentV1Machine.State) (left right : Instr) (values : Symbolic.Pair)
    (sourceAllowed : passive left = true) (targetAllowed : passive right = true)
    (bytes : Bytes.Related run.a source target) (links : Links.Related run source target)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec left source) (Word.exec right target) ∧
    Links.Related run (Word.exec left source) (Word.exec right target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase values (Arm64.exec left source.machine) (Arm64.exec right target.machine) := by
  obtain ⟨env,base,l,r⟩ := meaning
  have targetEmpty : ∀ candidate ∈ (some right : Option Instr).toList, Arm64.Conformance.stores candidate target.machine = [] := by
    intro candidate member
    have same : candidate = right := by simpa using member
    rw [same]
    exact passive_empty right target.machine targetAllowed
  exact ⟨Frames.bytes run source target left (some right) bytes (passive_empty left source.machine sourceAllowed)
      targetEmpty,
    Links.no_stores run source target left right links (passive_link left source.machine sourceAllowed) (passive_link right target.machine targetAllowed)
      (passive_empty left source.machine sourceAllowed) (passive_empty right target.machine targetAllowed),
    ⟨env,base,passive_meaning values.source env run.a.frames source.machine l left sourceAllowed,
      passive_meaning values.target env run.a.frames target.machine r right targetAllowed⟩⟩

theorem conditional_step (index : Nat) (values result : Symbolic.Pair)
    (allowed : conditional (Certificate.source index) = true)
    (checked : Symbolic.step index values = some result) :
    ∃ right guard, Certificate.selected index = some right ∧
      Symbolic.guard (Certificate.source index) values.source = some guard ∧
      Symbolic.guard right values.target = some guard ∧ result = values := by
  have raw : (do
      let instruction ← Certificate.selected index
      let first ← Symbolic.guard (Certificate.source index) values.source
      let second ← Symbolic.guard instruction values.target
      if first = second then some values else none) = some result := by
    cases shape : Certificate.source index <;> simp only [shape,conditional] at allowed <;> first
      | contradiction
      | (unfold Symbolic.step at checked; rw [shape] at checked; cases selectedEq : Certificate.selected index <;> rw [selectedEq] at checked <;> exact checked)
  cases selected : Certificate.selected index with
  | none => simp only [selected,Bind.bind,Option.bind] at raw; contradiction
  | some right =>
    cases first : Symbolic.guard (Certificate.source index) values.source with
    | none => simp only [selected,first,Bind.bind,Option.bind] at raw; contradiction
    | some g =>
      cases second : Symbolic.guard right values.target with
      | none => simp only [selected,first,second,Bind.bind,Option.bind] at raw; contradiction
      | some h =>
        simp only [selected,first,second,Bind.bind,Option.bind] at raw
        split at raw
        · rename_i equal
          subst h
          exact ⟨right,g,rfl,rfl,second,(Option.some.inj raw).symm⟩
        · contradiction

theorem guard_value (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : ScalarMeaning.Represents values environment frame state) (instruction : Instr)
    (allowed : conditional instruction = true)
    (notLink : ∀ nonzero r offset, instruction = .compareBranch .x64 nonzero r offset → r.toNat ≠ 30)
    (form : Metadata.guardForm instruction values = true) (guard : Symbolic.Guard)
    (computed : Symbolic.guard instruction values = some guard) :
    GuardSound.eval environment guard = predicate instruction state := by
  cases instruction <;> simp only [conditional] at allowed <;> try contradiction
  case branchCond condition offset => exact GuardSound.condition values environment frame state holds condition offset guard computed
  case compareBranch width nonzero r offset =>
    cases width with
    | w32 => contradiction
    | x64 => exact GuardSound.compare values environment frame state holds nonzero r offset (notLink nonzero r offset rfl) form guard computed

end STune.Split.Memory.ControlData
