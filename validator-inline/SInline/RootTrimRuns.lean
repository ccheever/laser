import SInline.RootTrimPrepared
import S4Shape.V2.ScanMemory.ReturnBarrier

-- @ref LLP 0002.003#118-s4-the-route — execute both real trim activations under their suspended caller stacks using the existing isolated helper refinement.
namespace SInline.RootTrim
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem trim_runs (setup : ScalarEntries.ScalarSetup inlineProgram LaserFragment.fn_950 "$callResult69" (S4Shape.V2.RootJoint.Physical.TrimAt begin finish) a c d) :
    ∃ result t u n k, begin ≤ result ∧ result ≤ finish ∧
      Segment lexerS3 LaserFragment.fn_950.body setup.source .returned [u64 result] t n ∧
      Segment inlineProgram LaserFragment.fn_950.body setup.target .returned [u64 result] u k ∧
      AccessSafe lexerS3 a n {setup.source with todo := .stmt LaserFragment.fn_950.body :: setup.source.todo} ∧
      AccessSafe inlineProgram a k {setup.target with todo := .stmt LaserFragment.fn_950.body :: setup.target.todo} ∧
      ImmutablePreserved lexerS3 a setup.source.state.mem t.state.mem ∧
      ImmutablePreserved inlineProgram a setup.target.state.mem u.state.mem ∧
      Effect LaserFragment.fn_950 setup.source t (fun _ => False) [] ∧
      Effect LaserFragment.fn_950 setup.target u (fun _ => False) [] ∧ PublicEqual (Public a) t u := by
  have eqF : withCallers setup.source.callers setup.entry.frozen = setup.source := by
    rw [setup.sourceEntry]; cases setup.source; rfl
  have eqV : withCallers setup.target.callers setup.entry.variant = setup.target := by
    rw [setup.targetEntry]; cases setup.target; rfl
  have lookupV : inlineProgram.function setup.entry.variant.frame.function = lexerS3.function setup.entry.variant.frame.function := by
    rw [setup.entry.entries.variantReady.1]; rfl
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,public_⟩ :=
    ScalarEntries.read_runs trimmed_at_refines setup.entry
      (by rw [setup.sourceEntry]; rfl) (by rw [setup.targetEntry]; rfl)
      (by rw [setup.sourceEntry]; exact setup.frozen.empty) (by rw [setup.targetEntry]; exact setup.variant.empty)
      (by decide +kernel) Round2.trimmed_syntax Round3.trimmed_continuation.1 Round3.trimmed_continuation.2
      (Round3.trimmed_oldActivation setup.entry.entries.frozenReady)
      (ScalarEntries.old_change_program (Round3.trimmed_oldActivation setup.entry.entries.variantReady) lookupV)
      setup.source.callers setup.target.callers
  rw [eqF] at runF effectF
  rw [eqV] at runV effectV
  have pre := setup.entry.pre
  rw [setup.sourceInput,setup.sourceEntry] at pre
  have sourcePre : S4Shape.V2.RootJoint.Physical.TrimAt begin finish a setup.source :=
    ⟨⟨rfl,setup.readySource⟩,pre.2.1,pre.2.2.1,pre.2.2.2.1,pre.2.2.2.2⟩
  obtain ⟨exit_,vs,stopped,m,other,post,_,_⟩ := (helper_summaries a).trimmed_end setup.source begin finish
    LaserFragment.fn_950 (by rfl) setup.source ⟨setup.readySource.1,sourcePre⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    obtain ⟨⟨result,vsEq,lower,upper⟩,_⟩ := post
    have same := S4Shape.V2.ScanMemory.ControlOrder.returned_segment_values runF other
    rw [vsEq] at same
    subst values
    refine ⟨result,t,u,n,k,lower,upper,runF,runV,?_,?_,?_,?_,effectF,effectV,?_⟩
    · simpa only [setup.sourceInput,setup.sourceEntry,withCallers] using safeF
    · simpa only [setup.targetInput,setup.targetEntry,withCallers] using safeV
    · simpa only [setup.sourceInput,setup.sourceEntry,withCallers] using immutableF
    · simpa only [setup.targetInput,setup.targetEntry,withCallers] using immutableV
    · simpa only [setup.sourceInput] using public_


#print axioms trim_runs
end SInline.RootTrim
