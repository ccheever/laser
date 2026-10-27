import SInline.RootDeclarationReplay
import SInline.RootStageBlocksAgree
import S4Shape.V2.RootJoint.DeclarationBranch

-- @ref LLP 0002.003#118-s4-the-route — pair the real declaration call branch using supplied preparation and resume data.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def callBranchV : Stmt := match Scalar.partD with | .ite _ _ y _ => y | _ => .skip
def argsV : Stmt := left callBranchV
def resultV : Stmt := right (right callBranchV)

theorem branchV_shape : callBranchV = .seq argsV (.seq callV resultV) := rfl
theorem partD_shape : Scalar.partD = .ite .skip (.local "$shortCircuitResult116") callBranchV .skip := rfl

theorem pair_inputs (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (inputs : Inputs c xs)
    (named : ∀ nv ∈ xs, nv.1 ∈ Stages.readNames stage) : Inputs d xs := by
  apply RootRead.inputs
  intro nv member
  exact (pair.reads nv.1 (named nv member)).symm.trans (inputs nv member)

private theorem args_execF (begin finish : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep CoreRules.Symbolic.noLengths (declArgsEnv begin finish) declArgs =
      .ok (declArgsAfter begin finish,none) := by exact decl_args_exec begin finish
private theorem args_execV (env : CoreRules.Symbolic.Env) :
    CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals keep CoreRules.Symbolic.noLengths env argsV = .ok (env,none) := by
  have code : argsV = .seq .skip .skip := rfl
  rw [code]; rfl
private theorem result_execF (b : Bool) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep CoreRules.Symbolic.noLengths [("$callResult123",.bool b)] declResult =
      .ok ([("$shortCircuitResult120",.bool b),("$callResult123",.bool b)],none) := by exact decl_result_exec b
private theorem result_execV (b : Bool) :
    CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals keep CoreRules.Symbolic.noLengths [("$callResult123",.bool b)] resultV =
      .ok ([("$shortCircuitResult120",.bool b),("$callResult123",.bool b)],none) := by
  have code : resultV = .assign "$shortCircuitResult120" (.local "$callResult123") := rfl
  rw [code]
  apply CoreRules.Symbolic.pure_assign (value := .bool b) _ (by rfl) (by decide +kernel) rfl
  rfl

theorem call_branch_pair (calls : Calls) (a : EntryInput) (c d : Config) (s : LexState) (count begin finish : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t u b, Checked lexerS3 a declarationCallBranch c .normal [] t ∧
      Checked inlineProgram a callBranchV d .normal [] u ∧ CallPost a s count base c d t u ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ Inputs u [("$shortCircuitResult120",.bool b)] := by
  have coordsV := pair_inputs pair coords (by simp [declArgsEnv,Stages.readNames,Stages.lineNames])
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,l1,a1,b1⟩ := RootStageBlocks.pure a
    {c with todo := .stmt (.seq declarationCall declResult) :: c.todo}
    {d with todo := .stmt (.seq callV resultV) :: d.todo} declArgs argsV
    _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) coords coordsV
    (args_execF begin finish) (args_execV _)
  have cm1 := current_after_scalar current e1 h1.immutable (Keeps.state k1)
  have argsF := inputs_of_agrees a1 (xs := [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (by simp [declArgsAfter,declArgsEnv,CoreRules.Symbolic.read,Option.toExcept])
  have argsV := inputs_of_agrees b1 (xs := declArgsEnv begin finish) (by simp [declArgsEnv,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨r,v,h2,g2,b,e2,f2,cm2,pair2,k2,l2,a2,b2⟩ := call_pair calls a
    {p with todo := .stmt declResult :: c.todo} {q with todo := .stmt resultV :: d.todo} s count begin finish
    (current_todo cm1 _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) ordered bound argsF argsV
  obtain ⟨t,u,h3,g3,e3,f3,pair3,k3,l3,a3,b3⟩ := RootStageBlocks.pure a
    {r with todo := c.todo} {v with todo := d.todo} declResult resultV
    _ _ _ _ (Split.live_todo cm2.2.1 _) (AttributeStep.pair_todo pair2 _ _)
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _) a2 b2 (result_execF b) (result_execV b)
  have cm3 := current_after_scalar cm2 e3 h3.immutable (Keeps.state k3)
  have outF := inputs_of_agrees a3 (xs := [("$shortCircuitResult120",.bool b)]) (by simp [CoreRules.Symbolic.read,Option.toExcept])
  have outV := inputs_of_agrees b3 (xs := [("$shortCircuitResult120",.bool b)]) (by simp [CoreRules.Symbolic.read,Option.toExcept])
  refine ⟨t,u,b,?_,?_,?_,outF,outV⟩
  · exact checked_seq h1 (checked_seq h2 h3)
  · rw [branchV_shape]; exact checked_seq g1 (checked_seq g2 g3)
  · exact ⟨b,e1.trans (e2.trans e3),f1.trans (f2.trans f3),cm3,pair3,
      k1.trans (k2.trans k3),l1.trans (l2.trans l3),
      inputs_of_agrees a3 (by simp [CoreRules.Symbolic.read,Option.toExcept]),
      inputs_of_agrees b3 (by simp [CoreRules.Symbolic.read,Option.toExcept])⟩

#print axioms call_branch_pair
end SInline.RootDeclaration
