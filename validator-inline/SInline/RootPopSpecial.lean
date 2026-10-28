import SInline.RootReinsertPair
import SInline.RootCleanFinishPair

-- @ref LLP 0002.003#118-s4-the-route — close attribute-only reinsertion and the common scan continuation for both root rows.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem special (calls : RootScan.Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (depth kept popped : Nat) (flag : Bool)
    (ready : PoppedReady a (parked a c l) l s depth kept popped flag)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt reinsertBranch :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt reinsertV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n))
    (one : popped=1) (larger : levelIndent c a.scratch (kept-1) < l.pos-s.base)
    (ledger : Ledger a s l.header.count) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery l.header.s.base) t u := by
  have keptPlus : kept+1=l.header.count := by have := ready.conserved; omega
  have old : IndentStack a c a.scratch (kept+1) s.base := by rw [keptPlus]; exact ready.oldStack
  have smaller : l.pos-s.base < levelIndent c a.scratch kept := by
    have old := ready.smaller
    simpa only [parked,S4Shape.V2.RootJoint.Indentation.Pop.parked,levelIndent,←keptPlus,Nat.add_sub_cancel] using old
  have ctx : LineContext a c l s kept depth := {ready.ctx with current := Structural.current_todo ready.ctx.current _}
  obtain ⟨p,q,pathF,pathV,paired,ctx,stack,held,codesV,pTodo,qTodo⟩ :=
    reinsert_pair a c d l s kept depth ctx old ready.stack.1 larger smaller ready.held pair liveV codesV todoF todoV
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have balance : Balances s l.header.count (kept+1) l.pos := by
    rw [keptPlus]; exact balances_unchanged a s l.header.count l.pos ledger basePos
  have codesF : Inputs p [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    exact held nv (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp [indentHeld])
  obtain ⟨t,u,⟨last⟩,final⟩ := clean_finish_pair calls scan a p q l s depth (kept+1) ctx stack balance paired (Split.live_after liveV pathV.effect) codesF codesV pTodo qTodo
  exact ⟨t,u,⟨⟨pathF.count+last.count,by have := last.positive; omega,pathF.steps.trans last.frozen,
    (⟨pathV.count,pathV.steps,CallLockstep.effect_bytes pathV.effect⟩ : RootPath.Prefix (rootWrites a) d q).trans last.variant⟩⟩,final⟩

#print axioms special
end SInline.RootIndentation.Pop
