import S6.ScanLine.NumericCallee
import S6.LexSpans.Entry
import S6.JointHelpers
import Validator.Showcase.LexerCore.RootPhysical.TrimReturn

/-!
[inferred] The supplied trimmed_end joint is enriched with S3's result bounds
at the same captured return. The actual callee Scope and caller stack are kept.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose the physical-line trimming call.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem trim_slice_plain : Plain.ContextOK (sliceEntry trimmedEnd s a "begin" "finish" begin finish).context := by
  intro pair member
  simp only [sliceEntry,calleeScope,callEntry,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · trivial
  · exact ⟨rfl,rfl⟩
  · exact ⟨rfl,rfl⟩

theorem trim_callee_spec (helpers : Joint.HelpersReady) (a : EntryInput) (c : Config) (entry : Scope)
    (begin finish : Nat) (ready : FrameReady LaserFragment.fn_950 c)
    (src : Source a c) (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [("begin@4967",u64 begin),("finish@4980",u64 finish)])
    (contract : Joint.Entry.trimmed_end a {c with callers := stoppedCallers c.callers} entry)
    (plain : Plain.ContextOK entry.context) :
    ∃ (value : Nat) (t : Config) (final : Scope),
      Checked lexerS3 a LaserFragment.fn_950.body c .returned [u64 value] {t with callers := c.callers} ∧
      t.frame = c.frame ∧ RootPhysical.TrimGuarantee .trim a c.state.mem begin finish value ∧
      Effect LaserFragment.fn_950 c {t with callers := c.callers} (fun _ => False) ∧
      BodyPath fullLayouts fullProgram trimmedEnd.body entry (.returned (Val.nat .size value)) final ∧
      final.context.heap = entry.context.heap := by
  have contractCopy := contract
  obtain ⟨_,_,_,_,_,_,_,_,_,_,heap⟩ := contractCopy
  let guarded := {c with callers := stoppedCallers c.callers}
  have specification : ∃ values t,
      Checked lexerS3 a LaserFragment.fn_950.body guarded .returned values t ∧
      ∃ n, values = [u64 n] ∧ RootPhysical.TrimGuarantee .trim a c.state.mem begin finish n ∧
        Effect LaserFragment.fn_950 guarded t (fun _ => False) := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      RootPhysical.trimmed_summary (helper_summaries a) .trim guarded begin finish LaserFragment.fn_950 rfl guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,src,ordered,bound,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    obtain ⟨⟨value,equal,guarantee⟩,effect⟩ := post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,value,equal,guarantee,effect⟩
  exact numeric_callee_spec helpers.trimmedEndNormal a c entry ready contract rfl rfl plain (by cbv) heap specification

#print axioms trim_callee_spec
end S6.LexSpans
