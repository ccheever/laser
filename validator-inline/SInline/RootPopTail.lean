import SInline.RootPopSpecial
import SInline.RootPopStage
import Validator.Showcase.LexerCore.RootIndentScan.DedentLoop

-- @ref LLP 0002.003#118-s4-the-route — only ordinary dedent remains after the proved joint pop, exception routing and attribute reinsertion.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def NormalReplay : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth popped : Nat),
  LineContext a c l s count depth → IndentStack a c a.scratch count l.pos →
  Inputs c (indentHeld (l.pos-s.base)) → Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) → LiveFrame inlineRoot d →
  Inputs c [("popped@7117",u64 popped)] → Inputs d [("popped@7117",u64 popped)] →
  Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)] → Credit a s.ntok popped → popped ≤ 5793 →
  Balances (emittedBy s popped) l.header.count count l.pos →
  c.todo = .stmt dedentBranch :: afterIndentTasks (marker l.header.s.base a.n) →
  d.todo = .stmt dedentV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n) →
  ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery l.header.s.base) t u

theorem tail_of_normal (calls : RootScan.Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) (normal : NormalReplay) : TailReplay := by
  intro a c d l s depth kept popped flag ready pair liveV inputsV todoV codesF codesV flat indent64 ledger
  obtain ⟨p,q,pathF,pathV,routed,paired,qInputs,pTodo,qTodo,codesV,memory⟩ :=
    route a c d l s depth kept popped flag ready pair liveV inputsV todoV codesV indent64
  have ctx : LineContext a p l s kept depth := {routed.ctx with current := Structural.current_todo routed.ctx.current _}
  by_cases specialCase : exception popped (l.pos-s.base) (levelIndent c a.scratch (kept-1)) flag
  · have chosen := specialCase
    obtain ⟨one,larger,attributeFlag⟩ := specialCase
    have largerP : levelIndent p a.scratch (kept-1) < l.pos-s.base := by simpa only [levelIndent,memory] using larger
    obtain ⟨t,u,⟨last⟩,final⟩ := special calls scan a p q l s depth kept popped flag routed paired (Split.live_after liveV pathV.effect) codesV
      (by simpa [chosen] using pTodo) (by simpa [chosen,reinsertV] using qTodo) one largerP ledger
    exact ⟨t,u,⟨⟨pathF.count+last.count,by have := last.positive; omega,pathF.steps.trans last.frozen,
      (⟨pathV.count,pathV.steps,CallLockstep.effect_bytes pathV.effect⟩ : RootPath.Prefix (rootWrites a) d q).trans last.variant⟩⟩,final⟩
  · have poppedF : Inputs p [("popped@7117",u64 popped)] := by
      intro nv member; have eq := List.mem_singleton.mp member; subst nv
      exact routed.inputs _ (by simp [popTestEnv])
    have poppedV : Inputs q [("popped@7117",u64 popped)] := by
      intro nv member; have eq := List.mem_singleton.mp member; subst nv
      exact qInputs _ (by simp [popTestEnv])
    have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
    have fewer : popped < l.header.count := by have := routed.conserved; have := routed.stack.1; omega
    have keptEq : l.header.count-popped=kept := by have := routed.conserved; omega
    have balance : Balances (emittedBy s popped) l.header.count kept l.pos := by
      simpa only [emittedBy,keptEq] using balances_pop a s l.header.count popped l.pos ledger basePos fewer flat
    have credit : Credit a s.ntok popped := by
      have paid := ledger.1.2.1
      have baseBound := ctx.current.2.2.2.1.2.2.2.2.1
      exact ⟨by omega,ledger.1.2.2.2.2⟩
    have limit : popped ≤ 5793 := by have := routed.conserved; have := routed.oldStack.2.1; omega
    obtain ⟨t,u,⟨last⟩,final⟩ := normal a p q l s kept depth popped ctx routed.stack routed.held paired (Split.live_after liveV pathV.effect) poppedF poppedV codesV credit limit balance
      (by simpa [specialCase] using pTodo) (by simpa [specialCase,dedentV] using qTodo)
    exact ⟨t,u,⟨⟨pathF.count+last.count,by have := last.positive; omega,pathF.steps.trans last.frozen,
      (⟨pathV.count,pathV.steps,CallLockstep.effect_bytes pathV.effect⟩ : RootPath.Prefix (rootWrites a) d q).trans last.variant⟩⟩,final⟩

#print axioms tail_of_normal
end SInline.RootIndentation.Pop
