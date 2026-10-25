import Validator.Showcase.LexerCore.NumberCall
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] Resume the actual number-helper return, preserving every old cell
except the single result destination. Helper proofs remain hypotheses.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — summary composition through checked returns.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem number_call_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (dst arg0 arg1 : Name) (site : Site) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .bool) (dstBound : target.cell < c.state.nextCell)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) (src : Source a c)
    (pool : Pool a c) (number : NumberSlice a c.state.mem begin finish)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : callRank LaserFragment.fn_938.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank LaserFragment.fn_938.name < callRank caller.frame.function) :
    ∃ t result, Checked lexerS3 a
      (.call [dst] LaserFragment.fn_938.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site)
      c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.frame.read t.state dst = .ok (.bool result) ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      c.state.nextCell+LaserFragment.fn_938.locals.length ≤ t.state.nextCell ∧
      (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
      (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
      (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
        ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False) := by
  let entry := { numberCallee a c dst begin finish with todo := [] }
  have prepared : prepareCall lexerS3 c [dst] LaserFragment.fn_938.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok { entry with todo := .stmt LaserFragment.fn_938.body :: entry.todo } :=
    number_call_prepared a c dst arg0 arg1 begin finish destination type read0 read1 src bounds currentRank callerRanks
  let post : Assertion := fun t => ∃ result,
    t.frame = c.frame ∧ t.callers = c.callers ∧
    t.frame.read t.state dst = .ok (.bool result) ∧
    t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
    c.state.nextCell+LaserFragment.fn_938.locals.length ≤ t.state.nextCell ∧
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
    (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
      ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False)
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary lexerS3 a c entry LaserFragment.fn_938
    [dst] LaserFragment.fn_938.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site
    (fun t => t.frame.function = LaserFragment.fn_938.name ∧ Entry LaserFragment.fn_938 entry t ∧ Source a t ∧
      Pool a t ∧ NumberSlice a t.state.mem begin finish ∧ Inputs t [("begin@4894",u64 begin),("end@4907",u64 finish)])
    (fun vs t => (∃ result, vs = [.bool result]) ∧ NumberCounters t (finish-begin) ∧
      Effect LaserFragment.fn_938 entry t (fun _ => False)) post prepared
    (helpers.number_overflows entry begin finish LaserFragment.fn_938 number_lookup)
    ⟨rfl,⟨rfl,number_ready a c dst begin finish fresh currentRank callerRanks⟩,
      number_source (dst := dst) src,number_pool (dst := dst) src pool,number,number_inputs a c dst begin finish⟩
    (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨⟨result,rfl⟩,counters,effect⟩
      rcases effect with ⟨frame,callers,next,future,bytes,initialized,cells,params,trace⟩
      let value : Value := .bool result
      let resumed : Config := ⟨t.state.setCell target.cell value,c.frame,c.todo,c.callers⟩
      have write : c.frame.write t.state dst value = .ok (t.state.setCell target.cell value) := by
        simp [Frame.write,destination,type,value,Ty.accepts,BEq.beq,instBEqWidth.beq,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
      have mem : t.state.mem = c.state.mem := by funext addr; exact (bytes addr (by simp)).1
      have init : t.state.initialized = c.state.initialized := by funext addr; exact (bytes addr (by simp)).2
      have assigned : assignValues c.frame t.state [dst] [value] = .ok (t.state.setCell target.cell value) := by
        simp only [assignValues,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have returnOk : returnValues { t with todo := rest } [value] = .ok (.next resumed) := by
        have arity : [value].length = t.frame.results.length := by
          rw [frame]; change _ = LaserFragment.fn_938.results.length; rw [number_results]; rfl
        have typed : (t.frame.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true := by
          rw [frame]; change (LaserFragment.fn_938.results.zip [value]).all _ = true; rw [number_results]; rfl
        have hr := return_frame t.frame (⟨c.frame,c.todo,[dst]⟩ : Caller) c.callers t.state
          (t.state.setCell target.cell value) rest [value] arity typed assigned
        simpa only [callers,entry,numberCallee] using hr
      have returned := step_return lexerS3 { t with todo := rest } es [value] (.next resumed) values returnOk
      have stepReturn : step lexerS3 t = .next resumed := by simpa only [←pending] using returned
      refine ⟨resumed,stepReturn,Or.inl rfl,?_,rfl,rfl,result,rfl,rfl,?_,mem,init,next,?_,?_,trace⟩
      · simpa only [resumed,State.setCell,mem] using immutable_refl lexerS3 a c.state.mem
      · exact read_setCell_same destination
      · intro cell lower
        change t.state.nextCell ≤ cell at lower
        have ne : cell ≠ target.cell := by
          have lowerNext : c.state.nextCell+LaserFragment.fn_938.locals.length ≤ t.state.nextCell := next
          omega
        simpa only [resumed,State.setCell,if_neg ne] using future cell lower
      · intro cell old notDestination
        have outside : ∀ binding ∈ entry.frame.bindings, binding.cell ≠ cell := by
          intro binding member
          have lower := (shifted_bounds LaserFragment.fn_938.locals c.state.nextCell binding member).2.2
          omega
        have preserved := cells cell (by change cell < c.state.nextCell+LaserFragment.fn_938.locals.length; omega) outside
        change (t.state.setCell target.cell value).cells cell = c.state.cells cell
        simp only [State.setCell,if_neg notDestination]
        exact preserved.trans (by
          change (if cell = c.state.nextCell+1 then some (u64 finish) else
            if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = _
          rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]))
  obtain ⟨result,properties⟩ := hpost
  exact ⟨resumed,result,checked,properties⟩

#print axioms number_call_checked
end Validator.Showcase.FragmentV1.Lexer
