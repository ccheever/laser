import Validator.Showcase.LexerCore.RootSnapshot.DeclarationRoot

/-! [inferred] Immutable source bytes retain the physical nonblank-line facts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — snapshot writes cannot alter the source or line coordinates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Structural
set_option backward.isDefEq.respectTransparency false

theorem line_facts_after (buffers : RootBuffers a c) (facts : LineFacts a c l)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (coords : Inputs t [("pos@5780",u64 l.pos),("end@5725",u64 l.finish),("next@5638",u64 l.next),
      ("tab@5805",.bool l.tab),("consumed@5293",u64 a.n)]) : LineFacts a t l := by
  rcases facts with ⟨header,base,lower,pos,finish,next,progress,space,comment,_⟩
  have same : ∀ i, i ≤ a.n → byteAt a t.state.mem i = byteAt a c.state.mem i := by
    intro i bound
    have byte := CoreRules.immutable_offset immutable (Simple.sourceRegion_member a) rfl
      (Simple.source_nowrap (root_source buffers)) (show i < (Simple.sourceRegion a).bytes by change i < a.n+64; omega)
    exact congrArg BitVec.toNat byte
  exact ⟨header,base,lower,pos,finish,next,progress,by simpa only [same l.pos (by omega)] using space,
    by simpa only [same l.pos (by omega),same (l.pos+1) (by omega)] using comment,coords⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
