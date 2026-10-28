import SInline.RootDeclarationPrepared
import S4Shape.V2.RootJoint.CallsScalarReturn
import S4Shape.V2.ScanMemory.ReturnBarrier

-- @ref LLP 0002.003#118-s4-the-route — run declaration under actual suspended roots using its isolated refinement and S3's frozen helper summary.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem declaration_runs (setup : ScalarEntries.ScalarSetup inlineProgram LaserFragment.fn_948 "$callResult123" (S4Shape.V2.RootJoint.SnapshotCopy.Declaration.DeclarationAt begin finish) a c d) :
    ∃ (result : Bool) (t u : Config) (n k : Nat),
      Segment lexerS3 LaserFragment.fn_948.body setup.source .returned [.bool result] t n ∧
      Segment inlineProgram LaserFragment.fn_948.body setup.target .returned [.bool result] u k ∧
      AccessSafe lexerS3 a n {setup.source with todo := .stmt LaserFragment.fn_948.body :: setup.source.todo} ∧
      AccessSafe inlineProgram a k {setup.target with todo := .stmt LaserFragment.fn_948.body :: setup.target.todo} ∧
      ImmutablePreserved lexerS3 a setup.source.state.mem t.state.mem ∧
      ImmutablePreserved inlineProgram a setup.target.state.mem u.state.mem ∧
      Effect LaserFragment.fn_948 setup.source t (fun _ => False) [] ∧
      Effect LaserFragment.fn_948 setup.target u (fun _ => False) [] ∧ PublicEqual (Public a) t u := by
  have eqF : withCallers setup.source.callers setup.entry.frozen = setup.source := by
    rw [setup.sourceEntry]; cases setup.source; rfl
  have eqV : withCallers setup.target.callers setup.entry.variant = setup.target := by
    rw [setup.targetEntry]; cases setup.target; rfl
  have lookupV : inlineProgram.function setup.entry.variant.frame.function = lexerS3.function setup.entry.variant.frame.function := by
    rw [setup.entry.entries.variantReady.1]; rfl
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,public_⟩ :=
    ScalarEntries.read_runs declaration_at_refines setup.entry
      (by rw [setup.sourceEntry]; rfl) (by rw [setup.targetEntry]; rfl)
      (by rw [setup.sourceEntry]; exact setup.frozen.empty) (by rw [setup.targetEntry]; exact setup.variant.empty)
      (by decide +kernel) Round2.declaration_syntax Round3.declaration_continuation.1 Round3.declaration_continuation.2
      (Round3.declaration_oldActivation setup.entry.entries.frozenReady)
      (ScalarEntries.old_change_program (Round3.declaration_oldActivation setup.entry.entries.variantReady) lookupV)
      setup.source.callers setup.target.callers
  rw [eqF] at runF effectF
  rw [eqV] at runV effectV
  have pre := setup.entry.pre
  rw [setup.sourceInput,setup.sourceEntry] at pre
  have sourcePre : S4Shape.V2.RootJoint.SnapshotCopy.Declaration.DeclarationAt begin finish a setup.source :=
    ⟨⟨rfl,setup.readySource⟩,pre.2.1,pre.2.2.1,pre.2.2.2.1,pre.2.2.2.2⟩
  obtain ⟨exit_,vs,stopped,m,other,post,_,_⟩ := (helper_summaries a).declaration setup.source begin finish
    LaserFragment.fn_948 (by rfl) setup.source ⟨setup.readySource.1,sourcePre⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    obtain ⟨⟨result,vsEq,meaning⟩,_⟩ := post
    have same := S4Shape.V2.ScanMemory.ControlOrder.returned_segment_values runF other
    rw [vsEq] at same
    subst values
    refine ⟨result,t,u,n,k,runF,runV,?_,?_,?_,?_,effectF,effectV,?_⟩
    · simpa only [setup.sourceInput,setup.sourceEntry,withCallers] using safeF
    · simpa only [setup.targetInput,setup.targetEntry,withCallers] using safeV
    · simpa only [setup.sourceInput,setup.sourceEntry,withCallers] using immutableF
    · simpa only [setup.targetInput,setup.targetEntry,withCallers] using immutableV
    · simpa only [setup.sourceInput] using public_

#print axioms declaration_runs
end SInline.RootDeclaration
