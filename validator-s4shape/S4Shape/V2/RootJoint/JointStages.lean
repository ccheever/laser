import S4Shape.V2.RootJoint.Relation
import S4Shape.V2.RootMemory.SuccessAssembly

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — retain the snapshot refusal initialization in the single joint root relation.
namespace S4Shape.V2.RootJoint.JointStages
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Snapshot initializes refusal before indentation, which may leave it alone.
The literal needs this read even though the older memory stage omitted it. -/
def Extra (stage : Stages.Stage) (d : Config) : Prop :=
  match stage with
  | .afterSnapshot _ => d.frame.read d.state "refusal@6753" = .ok (u32 0)
  | _ => True

def Aligned (a : EntryInput) (stage : Stages.Stage) (c d : Config) : Prop :=
  Stages.Aligned a stage c d ∧ Extra stage d

def Related (af av : EntryInput) (c d : Config) : Prop :=
  Stages.Entry af av c d ∨ ∃ stage, Aligned af stage c d

def To (a : EntryInput) (allowed : Stages.Stage → Prop) (c d : Config) : Prop :=
  ∃ stage, allowed stage ∧ Aligned a stage c d

def StageTransition (a : EntryInput) (stage : Stages.Stage) (allowed : Stages.Stage → Prop)
    (branch : Config → Prop := fun _ => True) : Prop :=
  ∀ c d, Aligned a stage c d → branch c →
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧ To a allowed t u

structure Rows : Prop where
  physical : EmitRefines → ScanRefines → ∀ a previous,
    Stages.StageTransition a (.header previous) Stages.PhysicalExit
      (fun c => c.frame.read c.state "s@5117.base" ≠ c.frame.read c.state "n@4773")
  snapshot : EmitRefines → ScanRefines → ∀ a base,
    StageTransition a (.lineTail base) (fun stage => stage = .afterSnapshot base)
  indentationScan : EmitRefines → ScanRefines → ∀ a base,
    StageTransition a (.afterSnapshot base) (fun stage => stage = .recovery base)
  refusal : EmitRefines → ScanRefines → ∀ a base,
    Stages.StageTransition a (.recovery base) Stages.HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" ≠ .ok (u32 0))

theorem physical_extra (allowed : Stages.PhysicalExit stage) : Extra stage d := by
  cases stage <;> first | trivial | contradiction

theorem header_extra (allowed : Stages.HeaderOrExit stage) : Extra stage d := by
  cases stage <;> first | trivial | contradiction

private theorem memory_advance (av : EntryInput)
    (transition : Stages.StageTransition af stage allowed branch)
    (extra : ∀ next, allowed next → ∀ d, Extra next d)
    (aligned : Aligned af stage c d) (selected : branch c) :
    FinalBoundary af c d ∨ ∃ t u,
      Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ Related af av t u := by
  obtain ⟨t,u,chunk,next,permitted,after⟩ := transition c d aligned.1 selected
  exact Or.inr ⟨t,u,chunk,Or.inr ⟨next,after,extra next permitted u⟩⟩

private theorem joint_advance (av : EntryInput)
    (transition : StageTransition af stage allowed branch)
    (aligned : Aligned af stage c d) (selected : branch c) :
    FinalBoundary af c d ∨ ∃ t u,
      Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ Related af av t u := by
  obtain ⟨t,u,chunk,next,_,after⟩ := transition c d aligned selected
  exact Or.inr ⟨t,u,chunk,Or.inr ⟨next,after⟩⟩

theorem advance_of_rows (rows : Rows) (emit : EmitRefines) (scan : ScanRefines) (af av : EntryInput) :
    Advance (Related af av) af := by
  intro c d related
  rcases related with entry | ⟨stage,aligned⟩
  · obtain ⟨t,u,chunk,after⟩ := InitializationStage.initialization af av c d entry
    exact Or.inr ⟨t,u,chunk,Or.inr ⟨.header none,after,trivial⟩⟩
  · cases stage with
    | header previous =>
      by_cases empty : c.frame.read c.state "s@5117.base" = c.frame.read c.state "n@4773"
      · exact memory_advance av (PhysicalExit.replay af previous) (fun _ h _ => physical_extra h) aligned empty
      · exact memory_advance av (rows.physical emit scan af previous) (fun _ h _ => physical_extra h) aligned empty
    | lineTail base => exact joint_advance av (rows.snapshot emit scan af base) aligned trivial
    | afterSnapshot base => exact joint_advance av (rows.indentationScan emit scan af base) aligned trivial
    | recovery base =>
      by_cases zero : c.frame.read c.state "refusal@6753" = .ok (u32 0)
      · exact memory_advance av (SuccessStage.replay af base) (fun _ h _ => header_extra h) aligned zero
      · exact memory_advance av (rows.refusal emit scan af base) (fun _ h _ => header_extra h) aligned zero
    | eof =>
      exact memory_advance av (EofStage.replay af) (by intro next h d; subst next; trivial) aligned trivial
    | returned => exact Or.inl (Stages.final_pair aligned.1)

#print axioms advance_of_rows
end S4Shape.V2.RootJoint.JointStages
