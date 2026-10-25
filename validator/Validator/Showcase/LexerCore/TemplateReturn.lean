import Validator.Showcase.LexerCore.TemplateBuffers
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] Both template results are assigned on the actual pending return.
The caller retains the committed prefix while the declared scratch tail may
change. No initial contents of that tail are assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded scratch effects and checked two-result return.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def TemplateAnswer (begin finish : Nat) (tag : Bool) (payload : Nat) : Prop :=
  (tag = false ∧ payload = 0) ∨ (tag = true ∧ begin < payload ∧ payload ≤ finish)

 theorem template_call_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (dst0 dst1 arg0 arg1 arg2 : Name) (site : Site)
    (begin finish committed scratch slots : Nat)
    (destination0 : c.frame.binding dst0 = .ok target0) (destination1 : c.frame.binding dst1 = .ok target1)
    (different : dst0 ≠ dst1) (differentCells : target0.cell ≠ target1.cell)
    (type0 : target0.decl.ty = .bool) (type1 : target1.decl.ty = .int .w64 .unsigned .size)
    (bound0 : target0.cell < c.state.nextCell) (bound1 : target1.cell < c.state.nextCell)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish))
    (read2 : c.frame.read c.state arg2 = .ok (u64 scratch)) (src : Source a c) (tokens : Tokens a c)
    (inside : begin < finish) (finishBound : finish ≤ a.n) (padding : finish+1 ≤ a.n+64)
    (tail : TemplateTail a committed scratch slots) (room : finish-begin ≤ slots)
    (tokPrefix : TokenPrefix a c committed)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 1 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function) :
    ∃ t tag payload, Checked lexerS3 a
      (.call [dst0,dst1] "template_end"
        [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] site)
      c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.frame.read t.state dst0 = .ok (.bool tag) ∧ t.frame.read t.state dst1 = .ok (u64 payload) ∧
      TemplateAnswer begin finish tag payload ∧ TokenPrefix a t committed ∧
      c.state.nextCell+112 ≤ t.state.nextCell ∧
      (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
      (∀ addr, ¬TokenRange a scratch (finish-begin) addr →
        t.state.mem addr = c.state.mem addr ∧ t.state.initialized addr = c.state.initialized addr) ∧
      (∀ addr, c.state.initialized addr = true → t.state.initialized addr = true) ∧
      (∀ cell, cell < c.state.nextCell → cell ≠ target0.cell → cell ≠ target1.cell →
        t.state.cells cell = c.state.cells cell) ∧
      (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
        ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → TokenRange a scratch (finish-begin) (e.addr+BitVec.ofNat 64 j)) := by
  let entry := { templateCallee a c dst0 dst1 begin finish scratch with todo := [] }
  have prepared : prepareCall lexerS3 c [dst0,dst1] "template_end"
      [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] =
      .ok { entry with todo := .stmt LaserFragment.fn_947.body :: entry.todo } :=
    template_call_prepared a c dst0 dst1 arg0 arg1 arg2 begin finish scratch destination0 destination1
      different type0 type1 read0 read1 read2 src tokens bounds currentRank callerRanks
  let post : Assertion := fun t => ∃ tag payload,
    t.frame = c.frame ∧ t.callers = c.callers ∧
    t.frame.read t.state dst0 = .ok (.bool tag) ∧ t.frame.read t.state dst1 = .ok (u64 payload) ∧
    TemplateAnswer begin finish tag payload ∧ TokenPrefix a t committed ∧
    c.state.nextCell+112 ≤ t.state.nextCell ∧
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ addr, ¬TokenRange a scratch (finish-begin) addr →
      t.state.mem addr = c.state.mem addr ∧ t.state.initialized addr = c.state.initialized addr) ∧
    (∀ addr, c.state.initialized addr = true → t.state.initialized addr = true) ∧
    (∀ cell, cell < c.state.nextCell → cell ≠ target0.cell → cell ≠ target1.cell →
      t.state.cells cell = c.state.cells cell) ∧
    (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
      ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → TokenRange a scratch (finish-begin) (e.addr+BitVec.ofNat 64 j))
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary lexerS3 a c entry LaserFragment.fn_947
    [dst0,dst1] "template_end" [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] site
    (fun t => t.frame.function = "template_end" ∧ Entry LaserFragment.fn_947 entry t ∧ Source a t ∧ Tokens a t ∧
      begin < finish ∧ finish ≤ a.n ∧ finish+1 ≤ a.n+64 ∧ TemplateTail a committed scratch slots ∧
      finish-begin ≤ slots ∧ TokenPrefix a t committed ∧
      Inputs t [("start@1450",u64 begin),("limit@1463",u64 finish),("scratch@1476",u64 scratch)])
    (fun vs t => (vs = [.bool false,u64 0] ∨ ∃ last, vs = [.bool true,u64 last] ∧ begin < last ∧ last ≤ finish) ∧
      Effect LaserFragment.fn_947 entry t (TokenRange a scratch (finish-begin)) ∧ TokenPrefix a t committed ∧
      (∀ i, i < finish-begin → entry.state.initialized (a.tokens+BitVec.ofNat 64 (16*(scratch+i))) = true →
        t.state.initialized (a.tokens+BitVec.ofNat 64 (16*(scratch+i))) = true)) post prepared
    (helpers.template_end entry begin finish committed scratch slots LaserFragment.fn_947 template_lookup)
    ⟨rfl,⟨rfl,template_ready a c dst0 dst1 begin finish scratch fresh currentRank callerRanks⟩,
      template_source (dst0 := dst0) (dst1 := dst1) src tokens,
      template_tokens (dst0 := dst0) (dst1 := dst1) src tokens,
      inside,finishBound,padding,tail,room,template_prefix (dst0 := dst0) (dst1 := dst1) tokPrefix,
      template_inputs a c dst0 dst1 begin finish scratch⟩
    (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨answer,effect,preservedPrefix,tailInit⟩
      obtain ⟨tag,payload,vsEq,answerMeaning⟩ : ∃ tag payload,
          vs = [.bool tag,u64 payload] ∧ TemplateAnswer begin finish tag payload := by
        rcases answer with eq | ⟨last,eq,lower,upper⟩
        · exact ⟨false,0,eq,Or.inl ⟨rfl,rfl⟩⟩
        · exact ⟨true,last,eq,Or.inr ⟨rfl,lower,upper⟩⟩
      subst vs
      rcases effect with ⟨frame,callers,next,future,bytes,initialized,cells,params,trace⟩
      let assignedState := (t.state.setCell target0.cell (.bool tag)).setCell target1.cell (u64 payload)
      let resumed : Config := ⟨assignedState,c.frame,c.todo,c.callers⟩
      have write0 : c.frame.write t.state dst0 (.bool tag) = .ok (t.state.setCell target0.cell (.bool tag)) := by
        simp [Frame.write,destination0,type0,Ty.accepts,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have write1 : c.frame.write (t.state.setCell target0.cell (.bool tag)) dst1 (u64 payload) = .ok assignedState := by
        simp [Frame.write,destination1,type1,assignedState,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
      have assigned : assignValues c.frame t.state [dst0,dst1] [.bool tag,u64 payload] = .ok assignedState := by
        simp only [assignValues,write0,write1,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have returnOk : returnValues { t with todo := rest } [.bool tag,u64 payload] = .ok (.next resumed) := by
        have arity : [.bool tag,u64 payload].length = t.frame.results.length := by rw [frame]; rfl
        have typed : (t.frame.results.zip [.bool tag,u64 payload]).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
        have hr := return_frame t.frame (⟨c.frame,c.todo,[dst0,dst1]⟩ : Caller) c.callers t.state
          assignedState rest [.bool tag,u64 payload] arity typed assigned
        simpa only [callers,entry,templateCallee] using hr
      have returned := step_return lexerS3 { t with todo := rest } es [.bool tag,u64 payload] (.next resumed) values returnOk
      have stepReturn : step lexerS3 t = .next resumed := by simpa only [←pending] using returned
      refine ⟨resumed,stepReturn,Or.inl rfl,?_,rfl,rfl,tag,payload,rfl,rfl,?_,?_,answerMeaning,preservedPrefix,next,?_,bytes,initialized,?_,trace⟩
      · exact immutable_refl lexerS3 a _
      · simp [resumed,assignedState,Frame.read,destination0,State.setCell,differentCells,Option.toExcept,Bind.bind,Except.bind]
      · exact read_setCell_same destination1
      · intro cell lower
        change t.state.nextCell ≤ cell at lower
        have lowerNext : c.state.nextCell+112 ≤ t.state.nextCell := next
        change assignedState.cells cell = none
        simp only [assignedState,State.setCell,if_neg (by omega : cell ≠ target1.cell),if_neg (by omega : cell ≠ target0.cell)]
        exact future cell lower
      · intro cell old not0 not1
        have outside : ∀ binding ∈ entry.frame.bindings, binding.cell ≠ cell := by
          intro binding member
          have lower := (shifted_bounds LaserFragment.fn_947.locals c.state.nextCell binding member).2.2
          omega
        have preserved := cells cell (by change cell < c.state.nextCell+112; omega) outside
        change assignedState.cells cell = c.state.cells cell
        simp only [assignedState,State.setCell,if_neg not1,if_neg not0]
        exact preserved.trans (by
          change (if cell = c.state.nextCell+2 then some (u64 scratch) else
            if cell = c.state.nextCell+1 then some (u64 finish) else
            if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = _
          rw [if_neg (by omega : cell ≠ c.state.nextCell+2),if_neg (by omega : cell ≠ c.state.nextCell+1),
            if_neg (by omega : cell ≠ c.state.nextCell)]))
  obtain ⟨tag,payload,properties⟩ := hpost
  exact ⟨resumed,tag,payload,checked,properties⟩

#print axioms template_call_checked
end Validator.Showcase.FragmentV1.Lexer
