import STune.Split.Memory.ControlData

-- @ref LLP 0002.003#34-producers — preserve the byte relation through actual calls, returns and conditional branches.
namespace STune.Split.Memory.ControlCases
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem passive (word : Instr) (allowed : ControlData.conditional word = true) : ControlData.passive word = true := by
  cases word <;> simp only [ControlData.conditional] at allowed <;> first | contradiction | rfl

theorem conditional_target (index : Nat) (bound : index < 6027)
    (allowed : ControlData.conditional (Certificate.source index) = true) :
    ∃ other, Certificate.selected index = some other ∧ ControlData.conditional other = true := by
  cases source : Certificate.source index <;> simp only [source,ControlData.conditional] at allowed <;> try contradiction
  case branchCond condition offset => exact ⟨_,ControlShape.condition index bound condition offset source,rfl⟩
  case compareBranch width nonzero r offset =>
    cases width with
    | w32 => contradiction
    | x64 =>
      rcases ControlShape.compare index bound nonzero r offset source with other | flags
      · obtain ⟨other,selected⟩ := other
        exact ⟨_,selected,rfl⟩
      · obtain ⟨condition,selected⟩ := flags
        exact ⟨_,selected,rfl⟩

theorem conditional (run : Run) (index : Nat) (bound : index < 6027) (source target : FragmentV1Machine.State)
    (values result : Symbolic.Pair) (allowed : ControlData.conditional (Certificate.source index) = true)
    (checked : Symbolic.step index values = some result)
    (bytes : Bytes.Related run.a source target) (links : Links.Related run source target)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) source.machine) (nextMachine (Certificate.selected index) target.machine) := by
  obtain ⟨other,selected,otherAllowed⟩ := conditional_target index bound allowed
  obtain ⟨word,guard,found,_,_,resultEq⟩ := ControlData.conditional_step index values result allowed checked
  rw [resultEq,selected]
  exact ControlData.passive_pair run source target _ other values (passive _ allowed) (passive _ otherAllowed) bytes links meaning

theorem branch (run : Run) (index : Nat) (bound : index < 6027) (source target : FragmentV1Machine.State)
    (pair : Machine run index source target) (values result : Symbolic.Pair) (called : Bool) (offset : Addr)
    (shape : Certificate.source index = .branch called offset)
    (checked : Symbolic.step index values = some result)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) source.machine) (nextMachine (Certificate.selected index) target.machine) := by
  have selected := ControlShape.branch index bound called offset shape
  unfold Symbolic.step at checked
  rw [shape,selected] at checked
  cases called with
  | false =>
    have resultEq : result = values := (Option.some.inj checked).symm
    rw [resultEq,shape,selected]
    exact ControlData.passive_pair run source target _ _ values rfl rfl pair.bytes pair.links meaning
  | true =>
    have resultEq : result = ⟨SClean.Symbolic.update values.source 30 (SClean.Symbolic.atom 8 index 30),
        SClean.Symbolic.update values.target 30 (SClean.Symbolic.atom 8 index 30)⟩ := (Option.some.inj checked).symm
    rw [resultEq,shape,selected]
    obtain ⟨env,base,l,r⟩ := meaning
    refine ⟨Frames.bytes run source target _ (some _) pair.bytes rfl ?_,
      Links.call run source target index offset _ bound (ControlShape.kept index _ selected) shape pair.sourcePC pair.targetPC pair.links,
      ⟨env,base,ScalarMeaning.call values.source env run.a.frames source.machine l offset _,
        ScalarMeaning.call values.target env run.a.frames target.machine r _ _⟩⟩
    intro candidate member
    have same : candidate = .branch true (Certificate.displacement index offset) := by simpa using member
    rw [same]
    rfl

theorem returned (run : Run) (index : Nat) (bound : index < 6027) (source target : FragmentV1Machine.State)
    (values result : Symbolic.Pair) (shape : Certificate.source index = .branchReg 30 true)
    (checked : Symbolic.step index values = some result)
    (bytes : Bytes.Related run.a source target) (links : Links.Related run source target)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) source) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) source.machine) (nextMachine (Certificate.selected index) target.machine) := by
  have selected := ControlShape.returned index bound shape
  unfold Symbolic.step at checked
  rw [shape,selected] at checked
  have resultEq : result = values := (Option.some.inj checked).symm
  rw [resultEq,shape,selected]
  exact ControlData.passive_pair run source target _ _ values rfl rfl bytes links meaning

end STune.Split.Memory.ControlCases
