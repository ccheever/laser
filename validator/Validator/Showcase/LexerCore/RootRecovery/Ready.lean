import Validator.Showcase.LexerCore.RootRecovery.CopyExec
import Validator.Showcase.LexerCore.RootRecovery.Preserve

/-!
[inferred] During restoration count already names the saved stack, while the
live records are initialized in order. The snapshot stays charged to old base.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recovery loop invariant.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

structure Ready (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol : Nat) : Prop where
  buffers : RootBuffers a c
  live : LiveFrame LaserFragment.fn_935 c
  callers : c.callers = []
  bounded : s.Bounded a
  reads : Inputs c (commonEnv a s count count savedDepth next refusal badCol)
  tokens : TokenPrefix a c s.ntok
  refs : RefusalPrefix a c s.nref
  saved : IndentStack a c (savedBase a) count s.base

structure CopyInv (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol i : Nat) : Prop where
  ready : Ready a c s count savedDepth next refusal badCol
  prefixLevels : LevelPrefix c a.scratch i
  copied : ∀ j, j < i → levelIndent c a.scratch j = levelIndent c (savedBase a) j

theorem Ready.todo (ready : Ready a c s count savedDepth next refusal badCol) (todo : List Task) :
    Ready a { c with todo := todo } s count savedDepth next refusal badCol :=
  ⟨ready.buffers,Split.live_todo ready.live _,ready.callers,ready.bounded,ready.reads,
    ready.tokens,ready.refs,ready.saved⟩

theorem CopyInv.todo (inv : CopyInv a c s count savedDepth next refusal badCol i) (todo : List Task) :
    CopyInv a { c with todo := todo } s count savedDepth next refusal badCol i :=
  ⟨inv.ready.todo _,inv.prefixLevels,inv.copied⟩

theorem Ready.local (ready : Ready a c s count savedDepth next refusal badCol)
    {t : Config} (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state)
    (reads : Inputs t (commonEnv a s count count savedDepth next refusal badCol)) :
    Ready a t s count savedDepth next refusal badCol := by
  have savedEq : levelIndent t (savedBase a) = levelIndent c (savedBase a) := by
    funext j; simp only [levelIndent,effect.2.1]
  exact ⟨⟨context_of_same_bytes ready.buffers.1 frame effect.2.1 effect.2.2.1,
      frame ▸ ready.buffers.2⟩,ready.live.local frame callers effect,callers.trans ready.callers,
    ready.bounded,reads,tokenPrefix_of_same_bytes ready.tokens effect.2.1 effect.2.2.1,
    by simpa only [RefusalPrefix,Initialized,effect.2.1,effect.2.2.1] using ready.refs,
    by simpa only [IndentStack,LevelPrefix,Initialized,savedEq,effect.2.2.1] using ready.saved⟩

theorem CopyInv.local (inv : CopyInv a c s count savedDepth next refusal badCol i)
    {t : Config} (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state)
    (reads : Inputs t (commonEnv a s count count savedDepth next refusal badCol)) :
    CopyInv a t s count savedDepth next refusal badCol i := by
  refine ⟨inv.ready.local frame callers effect reads,?_,?_⟩
  · simpa only [LevelPrefix,Initialized,effect.2.2.1] using inv.prefixLevels
  · simpa only [levelIndent,effect.2.1] using inv.copied

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
