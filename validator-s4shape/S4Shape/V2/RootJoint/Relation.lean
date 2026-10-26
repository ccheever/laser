import S4Shape.V2.RootJoint.Protection
import S4Shape.V2.RootMemory.CopyLoop

-- @ref LLP 0002.003#118-s4-the-route — one state relation and the same actual protected byte paths at every root stage.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

structure Origin where
  af : EntryInput
  av : EntryInput
  frozen : Config
  variant : Config
  pre : RootPre af frozen
  entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) frozen variant
  same : FragmentV1Machine.SameCaller lexerS3 af av frozen.state.mem variant.state.mem
  contract : InputContract shapeProgram av variant.state.mem
  pools : PoolsReady av variant
  prepared : RootMemory.Prepared variant

structure State (o : Origin) (stage : RootMemory.Stages.Stage) (c d : Config) : Prop where
  aligned : RootMemory.Stages.Aligned o.af stage c d
  authority : Authority.Invariant shapeProgram o.av d

structure Prefix (o : Origin) (c d t u : Config) where
  frozenCount : Nat
  frozen : Steps lexerS3 frozenCount c t
  variant : RootProgress.ReplayPrefix o.av d u
  bytes : ByteEffect (rootWrites o.af) d.state u.state

def Prefix.trans (first : Prefix o c d t u) (last : Prefix o t u f v) : Prefix o c d f v :=
  ⟨first.frozenCount+last.frozenCount,first.frozen.trans last.frozen,
    first.variant.trans last.variant,first.bytes.trans last.bytes⟩

theorem prefix_of_memory (o : Origin) (frozen : Steps lexerS3 count c t)
    (variant : RootMemory.ByteLockstep.Prefix (rootWrites o.af) d u)
    (authority : Authority.Invariant shapeProgram o.av d) :
    Nonempty (Prefix o c d t u) ∧ Authority.Invariant shapeProgram o.av u := by
  have path := Authority.steps bodies_safe variant.path authority
  have byteEffect : ByteEffect (rootWrites o.av) d.state u.state := by
    rw [← root_writes_same o.same]
    exact variant.bytes
  exact ⟨⟨⟨count,frozen,⟨variant.count,variant.path,path.1,immutable_of_bytes o.contract byteEffect⟩,variant.bytes⟩⟩,path.2⟩

def Transition (o : Origin) (stage : RootMemory.Stages.Stage)
    (allowed : RootMemory.Stages.Stage → Prop) (branch : Config → Prop := fun _ => True) : Prop :=
  ∀ c d, State o stage c d → branch c → ∃ t u next,
    Nonempty (Prefix o c d t u) ∧ allowed next ∧ State o next t u

theorem transition_of_memory (o : Origin)
    (row : RootMemory.Stages.StageTransition o.af stage allowed branch) : Transition o stage allowed branch := by
  intro c d paired selected
  obtain ⟨t,u,⟨chunk⟩,next,permitted,aligned⟩ := row c d paired.aligned selected
  obtain ⟨path,authority⟩ := prefix_of_memory o chunk.frozen chunk.variant paired.authority
  exact ⟨t,u,next,path,permitted,aligned,authority⟩

theorem initialization (o : Origin) : ∃ t u,
    Nonempty (Prefix o o.frozen o.variant t u) ∧ State o (.header none) t u := by
  obtain ⟨t,u,⟨chunk⟩,aligned⟩ := RootMemory.InitializationStage.initialization o.af o.av o.frozen o.variant
    ⟨o.pre,⟨o.entries⟩,o.same,o.contract,o.pools,o.prepared⟩
  obtain ⟨path,authority⟩ := prefix_of_memory o chunk.frozen chunk.variant
    (entry_invariant o.af o.av o.frozen o.variant o.pre o.entries o.same o.contract o.pools o.prepared)
  exact ⟨t,u,path,aligned,authority⟩

theorem eof (o : Origin) : Transition o .eof (fun stage => stage = .returned) :=
  transition_of_memory o (RootMemory.EofStage.replay o.af)

theorem structural (o : Origin) (base : Nat) : Transition o (.recovery base) RootMemory.Stages.HeaderOrExit
    (fun c => c.frame.read c.state "refusal@6753" = .ok (u32 0)) :=
  transition_of_memory o (RootMemory.SuccessStage.replay o.af base)

theorem physical_exit (o : Origin) (previous : Option (List Nat)) :
    Transition o (.header previous) RootMemory.Stages.PhysicalExit
      (fun c => c.frame.read c.state "s@5117.base" = c.frame.read c.state "n@4773") :=
  transition_of_memory o (RootMemory.PhysicalExit.replay o.af previous)

/-- The complete restoration loop is already a checked paired byte execution.
Its concrete Ready/Inputs premises and surrounding refusal control remain at
the recovery call site; this theorem adds joint protection to its actual path. -/
theorem restoration_prefix (o : Origin) (frozen : RootSplit.Path o.af c t)
    (variant : RootMemory.ByteLockstep.Prefix (rootWrites o.af) d u)
    (authority : Authority.Invariant shapeProgram o.av d) :
    Nonempty (Prefix o c d t u) ∧ Authority.Invariant shapeProgram o.av u :=
  prefix_of_memory o frozen.steps variant authority

#print axioms initialization
#print axioms eof
#print axioms structural
#print axioms restoration_prefix
end S4Shape.V2.RootJoint
