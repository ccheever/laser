import Validator.Showcase.LexerCore.RootRecovery.TailExec

/-!
[inferred] Install the incremented refusal count only after the whole new
record is initialized. Scalar updates preserve its byte resources.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — count and initialized-prefix synchronization.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config}

theorem current_reads (reads : Inputs c (commonEnv a s count savedCount depth next refusal badCol)) :
    Inputs c (s.values "s@5117" ++ [("count@5214",u64 count),("n@4773",u64 a.n),
      ("tok_cap@4807",u64 a.tokenCapacity)]) := by
  intro nv member
  apply reads nv
  rcases List.mem_append.mp member with member | member
  · exact List.mem_append_left _ member
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [commonEnv]

theorem current_local (current : Current a c s count)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : CoreRules.LocalEffect c.frame readonly c.state t.state)
    (bounded : after.Bounded a) (ntok : after.ntok = s.ntok) (nref : after.nref = s.nref)
    (reads : Inputs t (after.values "s@5117" ++ [("count@5214",u64 count),("n@4773",u64 a.n),
      ("tok_cap@4807",u64 a.tokenCapacity)])) : Current a t after count := by
  refine ⟨⟨context_of_same_bytes current.1.1 frame effect.2.1 effect.2.2.1,frame ▸ current.1.2⟩,
    current.2.1.local frame callers effect,callers.trans current.2.2.1,bounded,reads,?_,?_⟩
  · rw [ntok]
    exact tokenPrefix_of_same_bytes current.2.2.2.2.2.1 effect.2.1 effect.2.2.1
  · rw [nref]
    simpa only [RefusalPrefix,Initialized,effect.2.1,effect.2.2.1] using current.2.2.2.2.2.2

theorem stack_local (stack : IndentStack a c base count paid)
    (effect : CoreRules.LocalEffect c.frame readonly c.state t.state) : IndentStack a t base count paid := by
  have eq : levelIndent t base = levelIndent c base := by funext j; simp only [levelIndent,effect.2.1]
  simpa only [IndentStack,LevelPrefix,Initialized,eq,effect.2.2.1] using stack

theorem stack_paid (stack : IndentStack a c base count paid) (increase : paid ≤ nextPaid)
    (bound : nextPaid ≤ a.n) : IndentStack a c base count nextPaid := by
  rcases stack with ⟨lower,upper,_,prefixLevels,zero,increasing,sum,triangle⟩
  exact ⟨lower,upper,bound,prefixLevels,zero,increasing,Nat.le_trans sum increase,Nat.le_trans triangle increase⟩

structure RecoveredReady (a : EntryInput) (c : Config) (s : LexState)
    (count depth next refusal badCol : Nat) : Prop where
  current : Current a c (refusalState s depth) count
  reads : Inputs c (commonEnv a (refusalState s depth) count count depth next refusal badCol)
  stack : IndentStack a c a.scratch count s.base

theorem RecoveredReady.todo (ready : RecoveredReady a c s count depth next refusal badCol) (todo : List Task) :
    RecoveredReady a { c with todo := todo } s count depth next refusal badCol :=
  ⟨⟨ready.current.1,Split.live_todo ready.current.2.1 _,ready.current.2.2.1,
    ready.current.2.2.2.1,ready.current.2.2.2.2⟩,ready.reads,ready.stack⟩

theorem RecoveredReady.local (ready : RecoveredReady a c s count depth next refusal badCol)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : CoreRules.LocalEffect c.frame readonly c.state t.state)
    (reads : Inputs t (commonEnv a (refusalState s depth) count count depth next refusal badCol)) :
    RecoveredReady a t s count depth next refusal badCol :=
  ⟨current_local ready.current frame callers effect ready.current.2.2.2.1 rfl rfl (current_reads reads),
    reads,stack_local ready.stack effect⟩

theorem increment_path (written : Written a c s count depth next refusal badCol) (index : s.nref < 20)
    (todo : c.todo = .stmt incPart :: .stmt (.seq setRef stopPart) :: rest) :
    ∃ t, Path a c t ∧ RecoveredReady a t s count depth next refusal badCol ∧ t.todo = .stmt stopPart :: rest := by
  let env := ("$compoundPlace293",u64 s.nref)::commonEnv a (depthState s depth) count count depth next refusal badCol
  obtain ⟨p,first,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := pure_run written.live written.reads todo
    (inc_exec s.nref env index (by simp [env,CoreRules.Symbolic.read,Option.toExcept]))
  let env' := ("$assignmentRhs294",u64 1)::env
  have pInputs : Inputs p env' := inputs_of_agrees pAgree (by
    simp [env',env,commonEnv,depthState,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have pLive := written.live.local pFrame pCallers pEffect
  have second := unroll_seq (a := a) pLive pTodo
  let c1 := { p with todo := .stmt setRef :: .stmt stopPart :: rest }
  obtain ⟨t,third,tTodo,tFrame,tCallers,tEffect,tAgree⟩ := pure_run (c := c1)
    (Split.live_todo pLive _) pInputs rfl (set_ref_exec s.nref env'
      (by simp [env',env,CoreRules.Symbolic.read,Option.toExcept])
      (by simp [env',CoreRules.Symbolic.read,Option.toExcept]))
  have localEffect : CoreRules.LocalEffect c.frame protectedNames c.state t.state :=
    pEffect.trans (by simpa only [c1,pFrame] using tEffect)
  have frame : t.frame = c.frame := tFrame.trans pFrame
  have callers : t.callers = c.callers := tCallers.trans pCallers
  have reads : Inputs t (commonEnv a (refusalState s depth) count count depth next refusal badCol) :=
    inputs_of_agrees tAgree (by simp [env',env,commonEnv,depthState,refusalState,LexState.values,
      CoreRules.Symbolic.read,Option.toExcept])
  have bounded : (refusalState s depth).Bounded a :=
    ⟨written.bounded.1,by change s.nref+1 ≤ 20; omega,written.bounded.2.2⟩
  have current : Current a t (refusalState s depth) count :=
    ⟨⟨context_of_same_bytes written.buffers.1 frame localEffect.2.1 localEffect.2.2.1,frame ▸ written.buffers.2⟩,
      written.live.local frame callers localEffect,callers.trans written.callers,bounded,current_reads reads,
      tokenPrefix_of_same_bytes written.tokens localEffect.2.1 localEffect.2.2.1,
      by simpa only [RefusalPrefix,Initialized,localEffect.2.1,localEffect.2.2.1,refusalState,depthState] using written.refs⟩
  exact ⟨t,first.trans (second.trans third),⟨current,reads,stack_local written.stack localEffect⟩,tTodo⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
