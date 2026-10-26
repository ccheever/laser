import S4Shape.V2.Scan.Paths
import Validator.Showcase.LexerCore.Composition
import Validator.Showcase.LexerCore.Helpers

/-!
[observed] S3 already proves the frozen scan for the exact ScanPre resources.
This extraction supplies the real finite execution and its full postcondition,
without strengthening the caller or assuming a successful run.
-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — reuse the proved frozen IR composition.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

/-- Independent of every V2 syntax/transport row and of both leaf-refinement
premises. The frozen half of scan_progress is completely closed. -/
theorem frozen_scan_complete (a : EntryInput) (c : Config) (pre : ScanPre a c) :
    ∃ vs t n, Segment lexerS3 LaserFragment.fn_934.body c .returned vs t n ∧
      AccessSafe lexerS3 a n {c with todo := .stmt LaserFragment.fn_934.body :: c.todo} ∧
      ImmutablePreserved lexerS3 a c.state.mem t.state.mem := by
  obtain ⟨s,start,finish,available,entry,ready,inputs⟩ := pre
  have summary := scan_line_summary a (helper_summaries a) c s start finish available
    LaserFragment.fn_934 (by rfl)
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ := summary c ⟨entry.2.1,entry,ready,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨vs,t,n,segment,safe,immutable⟩

#print axioms frozen_scan_complete
end S4Shape.V2.ScanProgress
