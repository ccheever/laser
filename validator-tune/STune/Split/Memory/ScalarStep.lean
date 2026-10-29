import STune.Split.Memory.Frames
import STune.Split.Memory.MetadataSound

/-!
[inferred] Pure scalar recipes preserve actual meanings with independent dead
values. Their checked effects frame LR, retained memory and initialized ghosts.
-- @ref LLP 0002.003#34-producers — lift routed scalar recipes to the local joint machine relation.
-/
namespace STune.Split.Memory.ScalarStep
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def optional (next : Option Instr) (values : Nat → Term) : Option (Nat → Term) :=
  match next with | none => some values | some word => Symbolic.scalar word values

def paired (instruction : Instr) (next : Option Instr) (values : ScalarReplay.Pair) : Option ScalarReplay.Pair := do
  let left ← Symbolic.scalar instruction values.source
  let right ← optional next values.target
  pure ⟨left,right⟩

theorem supported (instruction : Instr) (checked : Metadata.scalar instruction = true) :
    SPromote.PureSound.supported instruction = true := by
  unfold Metadata.scalar at checked
  cases found : SPromote.Static.effects instruction with
  | none => simp only [found] at checked; contradiction
  | some summary =>
    simp only [found,Bool.and_eq_true] at checked
    exact checked.1.1

theorem pure_step (index : Nat) (values : ScalarReplay.Pair)
    (eligible : SPromote.PureSound.supported (Certificate.source index) = true) :
    Symbolic.step index values = paired (Certificate.source index) (Certificate.selected index) values := by
  cases word : Certificate.source index <;> simp only [word,SPromote.PureSound.supported] at eligible
  all_goals first | contradiction | (unfold Symbolic.step; rw [word]; cases selected : Certificate.selected index <;> rfl)

theorem forms (index : Nat) (eligible : SPromote.PureSound.supported (Certificate.source index) = true)
    (checked : Metadata.forms index = true) :
    Metadata.scalar (Certificate.source index) = true ∧
      (Certificate.selected index).toList.all Metadata.targetForm = true := by
  have identity : Metadata.forms index =
      (Metadata.scalar (Certificate.source index) && (Certificate.selected index).toList.all Metadata.targetForm) := by
    cases word : Certificate.source index <;> simp only [word,SPromote.PureSound.supported] at eligible
    all_goals first | contradiction | (unfold Metadata.forms; rw [word]; rfl)
  rw [identity] at checked
  simpa only [Bool.and_eq_true] using checked

theorem target_scalar (instruction : Instr) (values next : Nat → Term)
    (compiled : Symbolic.scalar instruction values = some next) (form : Metadata.targetForm instruction = true) :
    Metadata.scalar instruction = true := by
  cases instruction <;> first
    | exact form
    | (simp only [Symbolic.scalar,SClean.Scalar.compile,Bind.bind,Option.bind] at compiled; contradiction)

theorem empty (instruction : Instr) (state : Arm64.State) (eligible : SPromote.PureSound.supported instruction = true) :
    Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible
  all_goals first | contradiction | rfl

theorem link_frame (instruction : Instr) (state : Arm64.State) (checked : Metadata.scalar instruction = true) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
  obtain ⟨summary,raw,uses,definitions⟩ := MetadataSound.scalar instruction checked
  have eligible := supported instruction checked
  apply SPromote.SummarySound.register_frame instruction summary raw ?_ state 30 ?_
  · cases instruction <;> simp_all [SPromote.PureSound.supported,SPromote.SummarySound.NoWriteback]
  · intro member
    exact (definitions 30 member).2.1 rfl

theorem outputs (instruction : Instr) (next : Option Instr) (values result : ScalarReplay.Pair)
    (checked : paired instruction next values = some result) :
    ∃ left right, Symbolic.scalar instruction values.source = some left ∧ optional next values.target = some right ∧
      result = ⟨left,right⟩ := by
  unfold paired at checked
  cases source : Symbolic.scalar instruction values.source with
  | none => simp only [source,Bind.bind,Option.bind] at checked; contradiction
  | some left =>
    cases target : optional next values.target with
    | none => simp only [source,target,Bind.bind,Option.bind] at checked; contradiction
    | some right =>
      simp only [source,target,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      exact ⟨left,right,rfl,rfl,checked.symm⟩

theorem semantic (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (values result : ScalarReplay.Pair) (sourceChecked : Metadata.scalar (Certificate.source index) = true)
    (targetChecked : (Certificate.selected index).toList.all Metadata.targetForm = true)
    (checked : Symbolic.step index values = some result)
    (bytes : Bytes.Related run.a source target) (links : Links.Related run source target)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) source.machine) (nextState (Certificate.selected index) target).machine := by
  rw [pure_step index values (supported _ sourceChecked)] at checked
  obtain ⟨left,right,leftCompiled,rightCompiled,rfl⟩ := outputs _ _ values result checked
  obtain ⟨environment,base,leftMeaning,rightMeaning⟩ := meaning
  obtain ⟨summary,raw,uses,definitions⟩ := MetadataSound.scalar _ sourceChecked
  have sourceMeaning := ScalarMeaning.pure _ summary values.source left environment run.a.frames source.machine leftMeaning raw uses leftCompiled
  have sourceEmpty := empty _ source.machine (supported _ sourceChecked)
  have sourceLink := link_frame _ source.machine sourceChecked
  cases selected : Certificate.selected index with
  | none =>
    have rightEq : values.target = right := by simpa only [selected,optional,Option.some.injEq] using rightCompiled
    subst right
    refine ⟨Frames.bytes run source target _ none bytes sourceEmpty (by simp),
      Frames.links run source target _ none links sourceEmpty (by simp) sourceLink rfl,
      ⟨environment,base,sourceMeaning,rightMeaning⟩⟩
  | some word =>
    have targetCompiled : Symbolic.scalar word values.target = some right := by
      simpa only [selected,optional] using rightCompiled
    have targetForm := List.all_eq_true.mp targetChecked word (by simp only [selected,Option.toList_some,List.mem_singleton])
    have targetScalar := target_scalar word values.target right targetCompiled targetForm
    obtain ⟨targetSummary,targetRaw,targetUses,targetDefinitions⟩ := MetadataSound.scalar word targetScalar
    have targetMeaning := ScalarMeaning.pure word targetSummary values.target right environment run.a.frames target.machine rightMeaning
      targetRaw targetUses targetCompiled
    have targetEmpty : ∀ candidate ∈ (some word : Option Instr).toList, Arm64.Conformance.stores candidate target.machine = [] := by
      intro candidate member
      have same : candidate = word := by simpa using member
      subst candidate
      exact empty word target.machine (supported word targetScalar)
    exact ⟨Frames.bytes run source target _ (some word) bytes sourceEmpty targetEmpty,
      Frames.links run source target _ (some word) links sourceEmpty targetEmpty sourceLink (link_frame word target.machine targetScalar),
      ⟨environment,base,sourceMeaning,targetMeaning⟩⟩

#print axioms semantic
end STune.Split.Memory.ScalarStep
