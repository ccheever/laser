import S4Shape.V2.ScanValueSubst
import S4Shape.V2.FunctionSplit
import S4Shape.Cells
import Validator.Showcase.LexerCore.Composition
import Validator.Showcase.LexerCore.Helpers

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — reuse the frozen scan composition and its exact entry resources.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- A successful read at a freshly prepared entry is necessarily a formal.
Private temporary cells are uninitialized, even when their declaration survives
compaction. This is why entry matching need not compare removed locals. -/
theorem entry_read_formal (ready : FrameReady fn c)
    (success : c.frame.read c.state name = .ok value) :
    name ∈ fn.params.flatMap paramNames := by
  unfold Frame.read at success
  cases hb : c.frame.binding name with
  | error message => simp [hb,Bind.bind,Except.bind] at success
  | ok b =>
    have member := Hoare.CoreRules.binding_member hb
    have named := Hoare.CoreRules.binding_name hb
    by_cases present : name ∈ fn.params.flatMap paramNames
    · exact present
    · have empty := ready.2.2.2.2.2.2.2.1 b member (by simpa only [named] using present)
      simp [hb,empty,Bind.bind,Except.bind,Option.toExcept] at success

/-- Empty substitution environments are related at every actual paired entry,
including names of frozen temporaries that V2 removed. -/
theorem entry_subst_reads (entries : EntryPair fn vn visible c d) :
    SubstReads c.frame c.state d.frame d.state [] := by
  intro name value success
  have formal := entry_read_formal entries.frozenReady success
  simpa only [List.lookup_nil,Option.getD_none,eval] using
    (entries.formals name formal).symm.trans success

/-- Exact finite frozen execution supplied without a run or callee precondition
hypothesis. Its contract is retained as a postcondition, not re-derived from
lexical classification. This selects an execution; it does not identify an
arbitrary Segment endpoint. -/
theorem frozen_scan_run (a : EntryInput) (c : Config) (pre : ScanPre a c) :
    ∃ s : LexState, ∃ start finish available vs t n,
      ScanReady a c s start finish available ∧
      Inputs c (s.values "s@1319" ++ [("start@1300",u64 start),
        ("end@1289",u64 finish),("bad_col@1360",u32 1)]) ∧
      Segment lexerS3 LaserFragment.fn_934.body c .returned vs t n ∧
      ScanReturned a c s start finish available vs t ∧
      AccessSafe lexerS3 a n { c with todo := .stmt LaserFragment.fn_934.body :: c.todo } ∧
      ImmutablePreserved lexerS3 a c.state.mem t.state.mem := by
  obtain ⟨s,start,finish,available,entry,ready,inputs⟩ := pre
  have summary := scan_line_summary a (helper_summaries a) c s start finish available
    LaserFragment.fn_934 (by rfl)
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    summary c ⟨entry.2.1,entry,ready,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨s,start,finish,available,vs,t,n,ready,inputs,segment,post,safe,immutable⟩

#print axioms entry_read_formal
#print axioms entry_subst_reads
#print axioms frozen_scan_run
end S4Shape.V2.ScanValues
