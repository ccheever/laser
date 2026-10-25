import Validator.Showcase.LexerCore.RootSnapshot.DeclarationCall
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] Resume the actual decl-helper return, preserving every old cell
except the single result destination. Helper proofs remain hypotheses.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — summary composition through checked returns.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot.Declaration
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def DeclGuarantee (a : EntryInput) (m : Mem) (begin finish : Nat) (result : Bool) : Prop :=
  result = true ↔ DeclarationAt a m begin finish

 theorem decl_call_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (dst arg0 arg1 : Name) (site : Site) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .bool) (dstBound : target.cell < c.state.nextCell)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) (src : Source a c)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : callRank fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank fn.name < callRank caller.frame.function) :
    ∃ t result, Checked lexerS3 a
      (.call [dst] fn.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site)
      c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.frame.read t.state dst = .ok (.bool result) ∧
      DeclGuarantee a c.state.mem begin finish result ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      c.state.nextCell+fn.locals.length ≤ t.state.nextCell ∧
      (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
      (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
      (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
        ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False) := by
  let entry := { declCallee a c dst begin finish with todo := [] }
  have prepared : prepareCall lexerS3 c [dst] fn.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok { entry with todo := .stmt fn.body :: entry.todo } :=
    decl_call_prepared a c dst arg0 arg1 begin finish destination type read0 read1 src bounds currentRank callerRanks
  let post : Assertion := fun t => ∃ result,
    t.frame = c.frame ∧ t.callers = c.callers ∧
    t.frame.read t.state dst = .ok (.bool result) ∧ DeclGuarantee a c.state.mem begin finish result ∧
    t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
    c.state.nextCell+fn.locals.length ≤ t.state.nextCell ∧
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
    (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
      ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False)
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary lexerS3 a c entry fn
    [dst] fn.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site
    (fun t => t.frame.function = fn.name ∧ Entry fn entry t ∧ Source a t ∧
      begin ≤ finish ∧ finish ≤ a.n ∧ Inputs t [(first,u64 begin),(last,u64 finish)])
    (fun vs t => (∃ result, vs = [.bool result] ∧ DeclGuarantee a entry.state.mem begin finish result) ∧
      Effect fn entry t (fun _ => False)) post prepared
    (helpers.declaration entry begin finish fn decl_lookup)
    ⟨rfl,⟨rfl,decl_ready a c dst begin finish fresh currentRank callerRanks⟩,
      decl_source (dst := dst) src,ordered,finishBound,decl_inputs a c dst begin finish⟩
    (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨⟨result,rfl,guarantee⟩,effect⟩
      rcases effect with ⟨frame,callers,next,future,bytes,initialized,cells,params,trace⟩
      let value := Value.bool result
      let resumed : Config := ⟨t.state.setCell target.cell value,c.frame,c.todo,c.callers⟩
      have write : c.frame.write t.state dst value = .ok (t.state.setCell target.cell value) := by
        simp [Frame.write,destination,type,value,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
      have mem : t.state.mem = c.state.mem := by funext addr; exact (bytes addr (by simp)).1
      have init : t.state.initialized = c.state.initialized := by funext addr; exact (bytes addr (by simp)).2
      have assigned : assignValues c.frame t.state [dst] [value] = .ok (t.state.setCell target.cell value) := by
        simp only [assignValues,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have returnOk : returnValues { t with todo := rest } [value] = .ok (.next resumed) := by
        have arity : [value].length = t.frame.results.length := by
          rw [frame]; change _ = fn.results.length; rw [decl_results]; rfl
        have typed : (t.frame.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true := by
          rw [frame]; change (fn.results.zip [value]).all _ = true; rw [decl_results]; rfl
        have hr := return_frame t.frame (⟨c.frame,c.todo,[dst]⟩ : Caller) c.callers t.state
          (t.state.setCell target.cell value) rest [value] arity typed assigned
        simpa only [callers,entry,declCallee] using hr
      have returned := step_return lexerS3 { t with todo := rest } es [value] (.next resumed) values returnOk
      have stepReturn : step lexerS3 t = .next resumed := by simpa only [←pending] using returned
      refine ⟨resumed,stepReturn,Or.inl rfl,?_,rfl,rfl,result,rfl,rfl,?_,guarantee,mem,init,next,?_,?_,trace⟩
      · simpa only [resumed,State.setCell,mem] using immutable_refl lexerS3 a c.state.mem
      · exact read_setCell_same destination
      · intro cell lower
        change t.state.nextCell ≤ cell at lower
        have ne : cell ≠ target.cell := by
          have lowerNext : c.state.nextCell+fn.locals.length ≤ t.state.nextCell := next
          omega
        simpa only [resumed,State.setCell,if_neg ne] using future cell lower
      · intro cell old notDestination
        have outside : ∀ binding ∈ entry.frame.bindings, binding.cell ≠ cell := by
          intro binding member
          have lower := (shifted_bounds fn.locals c.state.nextCell binding member).2.2
          omega
        have preserved := cells cell (by change cell < c.state.nextCell+fn.locals.length; omega) outside
        change (t.state.setCell target.cell value).cells cell = c.state.cells cell
        simp only [State.setCell,if_neg notDestination]
        exact preserved.trans (by
          change (if cell = c.state.nextCell+1 then some (u64 finish) else
            if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = _
          rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]))
  obtain ⟨result,properties⟩ := hpost
  exact ⟨resumed,result,checked,properties⟩

#print axioms decl_call_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot.Declaration
