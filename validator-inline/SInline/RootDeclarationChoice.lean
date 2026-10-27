import SInline.RootDeclarationManual
import SInline.RootDeclarationFallback
import SInline.RootDeclarationBranch
import S4Shape.V2.RootJoint.ChoiceScalar

-- @ref LLP 0002.003#118-s4-the-route — execute the real manual/fallback newline choice once for both root projections.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem choice_pair (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid) (credit : Credit a s.ntok 1)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∃ t u, Checked lexerS3 a Snapshot.newlineChoice c .normal [] t ∧ Checked inlineProgram a newlineChoice d .normal [] u ∧
      EmitPost a s count paid base c d t u := by
  have refsBound : s.nref < 2^64 := by have := current.2.2.2.1.2.1; omega
  have countBound : s.ntok < 2^64 := by have := current.2.2.2.1.1; have := current.1.1.1.2.2.1; omega
  have startF : Inputs c (ChoiceScalar.choiceEnv s.nref s.ntok) := by
    intro nv member
    simp only [ChoiceScalar.choiceEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact current.2.2.2.2.1 _ (by simp [LexState.values])
  have startV : Inputs d (ChoiceScalar.choiceEnv s.nref s.ntok) := pair_inputs pair startF (by
    intro nv member
    simp only [ChoiceScalar.choiceEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> simp [Stages.readNames,Stages.coreNames])
  let branchF := Task.branch Snapshot.choiceCond manualNewline fallbackNewline
  let branchV := Task.branch choiceCond manual fallback
  obtain ⟨p,q,hp,gp,ep,fp,paired,kp,lp,ap,bp⟩ := RootStageBlocks.pure a
    {c with todo := branchF :: c.todo} {d with todo := branchV :: d.todo} Snapshot.choicePrep choicePrep
    _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) startF startV
    (ChoiceScalar.choice_exec s.nref s.ntok refsBound countBound) (ChoiceScalar.prep_execV _)
  have cm := current_after_scalar current ep hp.immutable (Keeps.state kp)
  have sm := stack_after_pure ep stack
  let flag := ChoiceScalar.choiceFlag s.nref s.ntok
  have testF : evalBool p.frame p.state Snapshot.choiceCond = .ok flag := by
    have read := ap _ _ (ChoiceScalar.choice_reads s.nref s.ntok)
    change (p.frame.read p.state "$shortCircuitResult128" >>= Value.asBool) = .ok flag
    rw [read]; rfl
  have testV : evalBool q.frame q.state choiceCond = .ok flag := by
    simp only [choiceCond]
    rw [evalBool,CoreRules.Symbolic.eval_sound bp (CoreRules.Symbolic.noLengths_sound _ _)
      _ _ (ChoiceScalar.conditionV s.nref s.ntok refsBound countBound)]
    rfl
  have branch : ∃ t u,
      Checked lexerS3 a (if flag then manualNewline else fallbackNewline) {p with todo := c.todo} .normal [] t ∧
      Checked inlineProgram a (if flag then manual else fallback) {q with todo := d.todo} .normal [] u ∧
      EmitPost a s count paid base p q t u := by
    cases selected : flag
    · obtain ⟨t,u,h,g,after⟩ := fallback_pair a {p with todo := c.todo} {q with todo := d.todo}
        s count paid (current_todo cm _) sm credit (Split.live_todo (Split.live_after (Split.live_todo liveV _) fp) _) (AttributeStep.pair_todo paired _ _)
      exact ⟨t,u,by simpa [selected] using h,by simpa [selected] using g,after⟩
    · have facts : s.nref = 0 ∧ 0 < s.ntok := of_decide_eq_true selected
      obtain ⟨t,u,h,g,e,f,ct,st,after,k,l⟩ := manual_pair a {p with todo := c.todo} {q with todo := d.todo} s count paid
        (current_todo cm _) sm facts.2 credit (Split.live_todo (Split.live_after (Split.live_todo liveV _) fp) _) (AttributeStep.pair_todo paired _ _)
      have bound : s.ntok+1 ≤ 2*a.n+1 := by have := credit.1; omega
      have cover : ∀ addr, TokenRange a s.ntok 1 addr → rootWrites a addr := fun _ wrote => token_writes_root bound wrote
      exact ⟨t,u,by simpa [selected] using h,by simpa [selected] using g,
        e.weaken cover,f.weaken cover,by simpa [emitted,facts.1] using ct,st,after,k,l⟩
  obtain ⟨t,u,hb,gb,eb,fb,ct,st,after,kb,lb⟩ := branch
  refine ⟨t,u,?_,?_,(ep.weaken (fun _ h => h.elim)).trans eb,(fp.weaken (fun _ h => h.elim)).trans fb,ct,st,after,?_,?_⟩
  · rw [newline_choice_shape]
    exact checked_ite Snapshot.choiceCond hp testF hb
  · rw [choice_shape]
    exact checked_ite choiceCond gp testV gb
  · intro name member; exact (kb name member).trans (kp name (List.mem_filter.mp member).1)
  · intro name member; exact (lb name member).trans (lp name (List.mem_filter.mp member).1)

#print axioms choice_pair
end SInline.RootDeclaration
