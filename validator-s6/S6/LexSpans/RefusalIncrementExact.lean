import Validator.Showcase.LexerCore.RootRecovery.Recovered

/-!
[inferred] Install the incremented refusal count only after the whole new
record is initialized. Scalar updates preserve its byte resources.
-- @ref LLP 0002.003.001#8-the-s6-pilot — expose actual refusal-count scalar effect.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open RootSplit RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config}

theorem increment_exact (written : Written a c s count depth next refusal badCol) (index : s.nref < 20)
    (todo : c.todo = .stmt incPart :: .stmt (.seq setRef stopPart) :: rest) :
    ∃ t, Path a c t ∧ RecoveredReady a t s count depth next refusal badCol ∧ t.todo = .stmt stopPart :: rest ∧
      CoreRules.LocalEffect c.frame protectedNames c.state t.state := by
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
  exact ⟨t,first.trans (second.trans third),⟨current,reads,stack_local written.stack localEffect⟩,tTodo,localEffect⟩

#print axioms increment_exact
end S6.LexSpans
