import S6.ScanLine.Entry
import Validator.Showcase.LexerCore.Composition
import Validator.Showcase.LexerCore.Helpers

/-!
[observed] S3 already supplies finite checked scan completion on `ScanReady`.
Reusing it does not prove source completion or assume a source execution.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the frozen IR certificate.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare

theorem scan_line_ir (a : EntryInput) (c : Config) (initial : LexState)
    (start finish available : Nat) (ready : FrameReady scanLineFn c)
    (entry : ScanReady a c initial start finish available)
    (inputs : Inputs c (initial.values "s@1319" ++ [("start@1300", u64 start),
      ("end@1289", u64 finish), ("bad_col@1360", u32 1)])) :
    ∃ values t, Checked lexerS3 a scanLineFn.body c .returned values t ∧
      ScanReturned a c initial start finish available values t := by
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    scan_line_summary a (helper_summaries a) c initial start finish available
      scanLineFn rfl c ⟨ready.1,⟨rfl,ready⟩,entry,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  exact ⟨values,t,⟨count,segment,safe,immutable⟩,post⟩

#print axioms scan_line_ir
end S6.ScanLine
