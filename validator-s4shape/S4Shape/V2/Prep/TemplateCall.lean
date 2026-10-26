import S4Shape.V2.Prep.AtEntry
import Validator.Showcase.LexerCore.TemplateBuffers

-- @ref LLP 0002.003#118-s4-the-route — prepare the unchanged template using the actual target buffer views.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem read_after_two (c : Config) (arg : Name) (v0 v1 : Value)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    c.frame.read ((c.state.setCell c.state.nextCell v0).setCell (c.state.nextCell+1) v1) arg =
      c.frame.read c.state arg := by
  unfold Frame.read
  cases hb : c.frame.binding arg with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (Hoare.binding_member hb)
    simp [Bind.bind,Except.bind,State.setCell,show b.cell ≠ c.state.nextCell from by omega,
      show b.cell ≠ c.state.nextCell+1 from by omega]

 theorem template_prepare_from_buffers (p : Program)
    (lookup : p.function "template_end" = .ok LaserFragment.fn_947) (a : EntryInput) (c : Config) (dst0 dst1 arg0 arg1 arg2 : Name)
    (begin finish scratch : Nat)
    (destination0 : c.frame.binding dst0 = .ok target0) (destination1 : c.frame.binding dst1 = .ok target1)
    (different : dst0 ≠ dst1) (type0 : target0.decl.ty = .bool) (type1 : target1.decl.ty = .int .w64 .unsigned .size)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish))
    (read2 : c.frame.read c.state arg2 = .ok (u64 scratch))
    (sourceBuffer : c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩)
    (tokenBuffer : c.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : 1 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function) :
    prepareCall p c [dst0,dst1] "template_end"
      [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] =
      .ok (templateCallee a c dst0 dst1 begin finish scratch) := by
  have self : (c.frame.function == "template_end") = false := by
    have ne : c.frame.function ≠ "template_end" := by intro eq; simp [eq,callRank] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == "template_end") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ "template_end" := by intro eq; simp [eq,callRank] at rank
    simpa using ne
  have getBinding : ∀ arg value, c.frame.read c.state arg = .ok value → ∃ b, c.frame.binding arg = .ok b := by
    intro arg value read
    unfold Frame.read at read
    cases hb : c.frame.binding arg with
    | error msg => simp [hb,Bind.bind,Except.bind] at read
    | ok b => exact ⟨b,rfl⟩
  obtain ⟨b0,binding0⟩ := getBinding arg0 _ read0
  obtain ⟨b1,binding1⟩ := getBinding arg1 _ read1
  obtain ⟨b2,binding2⟩ := getBinding arg2 _ read2
  have collision : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ ("b" = x.name ∨ "toks" = x.name) := by
    rintro ⟨x,hx,hr,hn⟩
    rcases hn with hn | hn
    · have eq := Hoare.buffer_name_injective (Hoare.distinct_nodup names) hx (Hoare.buffer_member sourceBuffer) hn.symm
      subst x
      cases role_constant_of_beq hr
    · have eq := Hoare.buffer_name_injective (Hoare.distinct_nodup names) hx (Hoare.buffer_member tokenBuffer) hn.symm
      subst x
      cases role_constant_of_beq hr
  have allocation := allocate_frame_from_zero LaserFragment.fn_947 c.state template_unique
    template_locals_valid (by rw [template_results]; rfl) template_allocation
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  have read0After : c.frame.read { c.state with nextCell := c.state.nextCell+112 } arg0 = .ok (u64 begin) := read0
  have read1After : c.frame.read
      (({ c.state with nextCell := c.state.nextCell+112 }).setCell c.state.nextCell (u64 begin)) arg1 = .ok (u64 finish) := by
    have bound := bounds b1 (Hoare.binding_member binding1)
    simpa [Frame.read,binding1,State.setCell,show b1.cell ≠ c.state.nextCell from by omega,
      Bind.bind,Except.bind] using read1
  have read2After : c.frame.read
      ((({ c.state with nextCell := c.state.nextCell+112 }).setCell c.state.nextCell (u64 begin)).setCell
        (c.state.nextCell+1) (u64 finish)) arg2 = .ok (u64 scratch) :=
    (read_after_two c arg2 (u64 begin) (u64 finish) bounds).trans read2
  have dst0Type : (target0.decl.ty == .bool) = true := by rw [type0]; rfl
  have dst1Type : (target1.decl.ty == .int .w64 .unsigned .size) = true := by rw [type1]; rfl
  have uniqueDest : distinct [dst0,dst1] = true := by
    apply distinct_of_nodup
    simp [different]
  have length : LaserFragment.fn_947.locals.length = 112 := rfl
  have name : LaserFragment.fn_947.name = "template_end" := rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    lookup,Bind.bind,Except.bind,template_results,List.length_cons,List.length_nil,Nat.reduceAdd,
    uniqueDest,Bool.not_true,Bool.or_self,beq_self_eq_true,List.mapM,List.mapM.loop,destination0,destination1,
    Pure.pure,Except.pure,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dst0Type,dst1Type,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [template_params,prepareArgs,prepareArg,type0,type1,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,collision,sourceBuffer,tokenBuffer,Showcase.FragmentV1.reads,overlap,binding0,binding1,binding2,
    Showcase.FragmentV1.eval,length,name,read0After,read1After,read2After,Frame.write,template_first_binding,template_last_binding,
    template_third_binding,templateCallee,templateState,templateFrame,templateBuffers,accepts64,BEq.beq,
    instBEqRoot.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms template_prepare_from_buffers
end S4Shape.Callee
