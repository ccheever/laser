import Validator.Showcase.LexerCore.RootRecovery.MemoryRun

/-!
[inferred] Restore saved depth only when no token was scanned; otherwise zero
it. This stage copies initialized scalars and leaves all byte resources intact.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bracket-depth recovery.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

structure DepthReady (a : EntryInput) (c : Config) (s : LexState)
    (count depth next refusal badCol : Nat) : Prop where
  current : Current a c (depthState s depth) count
  reads : Inputs c (commonEnv a (depthState s depth) count count depth next refusal badCol)
  stack : IndentStack a c a.scratch count s.base

theorem depth_bounded (bounded : s.Bounded a) (depth : savedDepth ≤ s.base) :
    (depthState s savedDepth).Bounded a := by
  rcases bounded with ⟨ntok,nref,_,line,base,seen,first,second⟩
  refine ⟨ntok,nref,?_,line,base,seen,first,second⟩
  change (if s.seen > 0 then 0 else savedDepth) ≤ a.n
  split <;> omega

theorem prepare_depth (ready : Ready a c s count depth next refusal badCol)
    (stack : IndentStack a c a.scratch count s.base) (depthBound : depth ≤ s.base)
    (todo : c.todo = .stmt depthPart :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ DepthReady a t s count depth next refusal badCol ∧
      Inputs t (("$index287",u64 s.nref)::commonEnv a (depthState s depth) count count depth next refusal badCol) := by
  have seenBound : s.seen < 2^64 := by have max : a.n ≤ 16777214 := ready.buffers.1.1.1; have seen := ready.bounded.2.2.2.2.2.1; omega
  obtain ⟨t,path,tTodo,frame,callers,effect,agree⟩ := pure_run ready.live ready.reads todo
    (depth_exec a s count depth next refusal badCol seenBound)
  have reads : Inputs t (commonEnv a (depthState s depth) count count depth next refusal badCol) :=
    inputs_of_agrees agree (by simp [depthEnv,commonEnv,LexState.values,depthState,CoreRules.Symbolic.read,Option.toExcept])
  have savedEq : levelIndent t a.scratch = levelIndent c a.scratch := by
    funext j; simp only [levelIndent,effect.2.1]
  have current : Current a t (depthState s depth) count :=
    ⟨⟨context_of_same_bytes ready.buffers.1 frame effect.2.1 effect.2.2.1,frame ▸ ready.buffers.2⟩,
      ready.live.local frame callers effect,callers.trans ready.callers,depth_bounded ready.bounded depthBound,
      by
        intro nv member
        apply reads nv
        rcases List.mem_append.mp member with member | member
        · exact List.mem_append_left _ member
        · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with rfl | rfl | rfl <;> simp [commonEnv],
      tokenPrefix_of_same_bytes ready.tokens effect.2.1 effect.2.2.1,
      by simpa only [RefusalPrefix,Initialized,effect.2.1,effect.2.2.1,depthState] using ready.refs⟩
  refine ⟨t,path,tTodo,⟨current,reads,?_⟩,?_⟩
  · simpa only [IndentStack,LevelPrefix,Initialized,savedEq,effect.2.2.1] using stack
  · apply inputs_of_agrees agree
    simp [depthEnv,commonEnv,LexState.values,depthState,CoreRules.Symbolic.read,Option.toExcept]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
