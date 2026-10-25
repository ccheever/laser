import Validator.Showcase.LexerCore.RootRecovery.Depth
import Validator.Showcase.LexerCore.RootRecovery.RefusalFacts

/-!
[inferred] Compose the three actual refusal-field programs. Earlier refusal
records, committed tokens and the restored levels keep their resources.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized refusal append and exact field footprints.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

structure Written (a : EntryInput) (c : Config) (s : LexState)
    (count depth next refusal badCol : Nat) : Prop where
  buffers : RootBuffers a c
  live : LiveFrame LaserFragment.fn_935 c
  callers : c.callers = []
  bounded : (depthState s depth).Bounded a
  reads : Inputs c (("$compoundPlace293",u64 s.nref)::commonEnv a (depthState s depth) count count depth next refusal badCol)
  tokens : TokenPrefix a c s.ntok
  refs : RefusalPrefix a c (s.nref+1)
  stack : IndentStack a c a.scratch count s.base

theorem buffers_after (buffers : RootBuffers a c) (path : Path a c t) : RootBuffers a t :=
  ⟨context_of_immutable buffers.1 path.effect.1 path.effect.2.2.2.2.2.1 path.immutable,
    path.effect.1 ▸ buffers.2⟩

theorem write_fields (ready : DepthReady a c s count depth next refusal badCol)
    (todo : c.todo = .stmt idPart :: .stmt otherFields :: rest) (index : s.nref < 20)
    (refusalBounds : 1 ≤ refusal ∧ refusal ≤ 7) (lineBounds : 1 ≤ s.line ∧ s.line ≤ a.n)
    (colBounds : 1 ≤ badCol ∧ badCol ≤ a.n+1)
    (idReads : Inputs c (("$index287",u64 s.nref)::commonEnv a (depthState s depth) count count depth next refusal badCol)) :
    ∃ t, Path a c t ∧ Written a t s count depth next refusal badCol ∧
      t.todo = .stmt incPart :: .stmt (.seq setRef stopPart) :: rest := by
  let env := commonEnv a (depthState s depth) count count depth next refusal badCol
  have live := ready.current.2.1
  have buffers := ready.current.1
  obtain ⟨p,idPath,pTodo,pEffect,pRel,pAgree,pBytes⟩ := memory_run buffers live idReads todo
    (id_exec a c.state s.nref refusal (("$index287",u64 s.nref)::env) index
      (by simp [Symbolic.read,Option.toExcept])
      (by simp [env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept]))
    (ref_field_bytes buffers index c.state "id" 0 refusal _ (by omega)) (ref_covers index)
  have pBuffers := buffers_after buffers idPath
  have pLive := Split.live_after live idPath.effect
  have pReads : Inputs p env := inputs_hoare pAgree (by
    simp [env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept])
  have shapeTodo : p.todo = .stmt (.seq linePart (.seq colPart (.seq incPart (.seq setRef stopPart)))) :: rest := by
    simpa only [other_shape] using pTodo
  have first := unroll_seq (a := a) pLive shapeTodo
  let c1 := { p with todo := .stmt linePart :: .stmt (.seq colPart (.seq incPart (.seq setRef stopPart))) :: rest }
  obtain ⟨q,linePath,qTodo,qEffect,qRel,qAgree,qBytes⟩ := memory_run (c := c1) pBuffers (Split.live_todo pLive _) pReads rfl
    (line_exec a p.state s.nref s.line env index
      (by simp [env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept])
      (by simp [env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept]))
    (ref_field_bytes pBuffers index p.state "line" 4 s.line _ (by omega)) (ref_covers index)
  have qBuffers := buffers_after (c := c1) pBuffers linePath
  have qLive := Split.live_after (Split.live_todo pLive _) linePath.effect
  have colReads : Inputs q (("$index291",u64 s.nref)::env) := inputs_hoare qAgree (by
    simp [lineEnv,env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept])
  have second := unroll_seq (a := a) qLive qTodo
  let c2 := { q with todo := .stmt colPart :: .stmt (.seq incPart (.seq setRef stopPart)) :: rest }
  obtain ⟨t,colPath,tTodo,tEffect,tRel,tAgree,tBytes⟩ := memory_run (c := c2) qBuffers (Split.live_todo qLive _) colReads rfl
    (col_exec a q.state s.nref badCol (("$index291",u64 s.nref)::env) index
      (by simp [Symbolic.read,Option.toExcept])
      (by simp [env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept])
      (by simp [env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept]))
    (ref_field_bytes qBuffers index q.state "col" 8 badCol _ (by omega)) (ref_covers index)
  have tLive := Split.live_after (Split.live_todo qLive _) colPath.effect
  have third := unroll_seq (a := a) tLive tTodo
  let final := { t with todo := .stmt incPart :: .stmt (.seq setRef stopPart) :: rest }
  have path : Path a c final := idPath.trans (first.trans (linePath.trans (second.trans (colPath.trans third))))
  have bytes : ByteEffect (refWrites a s.nref) c.state final.state := pBytes.trans (qBytes.trans tBytes)
  have modelMem : final.state.mem = (refusalModel a c.state s.nref refusal s.line badCol).mem := by
    simp only [final,tRel.2.2.1,colModel,storedState,recordAccess,State.markInitialized,c2,
      qRel.2.2.1,lineModel,c1,pRel.2.2.1,refusalModel,idModel]
  have modelInit : final.state.initialized = (refusalModel a c.state s.nref refusal s.line badCol).initialized := by
    simp only [final,tRel.2.2.2.1,colModel,storedState,recordAccess,State.markInitialized,c2,
      qRel.2.2.2.1,lineModel,c1,pRel.2.2.2.1,refusalModel,idModel]
  have refs := refusal_prefix buffers ready.current.2.2.2.2.2.2 index refusalBounds lineBounds colBounds
    bytes modelMem modelInit
  refine ⟨final,path,?_,rfl⟩
  refine ⟨buffers_after buffers path,Split.live_after live path.effect,
    path.effect.2.1.trans ready.current.2.2.1,ready.current.2.2.2.1,?_,
    ref_token_prefix buffers bytes index ready.current.2.2.2.2.2.1,refs,
    ref_stack buffers bytes index ready.stack⟩
  exact inputs_hoare tAgree (by
    simp [colEnv,env,commonEnv,LexState.values,depthState,Symbolic.read,Option.toExcept])

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
