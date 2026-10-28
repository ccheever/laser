import S6.ScanLine.Local
import S6.ScanLine.Syntax

/-!
[inferred] The selected whitespace arm pairs S3's checked continue segment
with the two source statements and retains every shared observation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — first measured generic arm composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem whitespace_joint (_callees : Callees) (a : EntryInput) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat) (s : Scope)
    (live : LiveFrame scanLineFn c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (space : spaceByte (byteAt a c.state.mem cursor) = true)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (read : machineRead s.context s.loans "i" = .ok (Val.nat .size cursor))
    (allowed : (s.readonly.contains "i" || s.loans.contains "i") = false) :
    ∃ t final,
      Checked lexerS3 a Scan.body c .continueLoop [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      BodyPath fullLayouts fullProgram whitespace s .continueLoop final ∧
      ScanInvariant a t initial current start finish (cursor+1) available ∧
      SharedStateAgree scanLineFn c.frame t.state final.context := by
  obtain ⟨t,checked,frame,effect,afterInv,_,_,_⟩ :=
    Scan.whitespace_body_checked a c initial current start finish cursor available
      live.shape live.distinct inv endRead inside space
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have hn : a.n ≤ 16777214 := inv.1.1.1.1
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  let final := {s with context := s.context.set "i" (Val.nat .size (cursor+1))}
  have source : BodyPath fullLayouts fullProgram whitespace s .continueLoop final := by
    rw [whitespace_shape]
    exact (whitespace_source read allowed (by change cursor+1 ≤ 9007199254740991; omega)).to_path
  exact ⟨t,final,checked,frame,callers,source,afterInv,
    shared_set_local (shared_read_effect shared effect) (by decide) (by decide)⟩

#print axioms whitespace_joint
end S6.ScanLine
