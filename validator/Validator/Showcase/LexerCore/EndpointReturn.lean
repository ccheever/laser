import Validator.Showcase.LexerCore.EndpointCall
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] Resume the actual endpoint-helper return, preserving every old cell
except the single result destination. Helper proofs remain hypotheses.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — summary composition through checked returns.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def EndpointGuarantee (h : EndpointHelper) (a : EntryInput) (m : Mem)
    (begin finish result : Nat) : Prop :=
  begin ≤ result ∧ result ≤ finish ∧
  match h with
  | .ident => begin < finish → wordByte (byteAt a m begin) = true → begin < result
  | .vendor => result = begin ∨ begin+7 < result

 theorem endpoint_summary (helpers : HelperSummaries a) (h : EndpointHelper)
    (before : Config) (begin finish : Nat) :
    FunctionSummary lexerS3 a h.fn.name
      (fun t => Entry h.fn before t ∧ Source a t ∧ begin ≤ finish ∧ finish ≤ a.n ∧
        Inputs t [(h.first,u64 begin),(h.last,u64 finish)])
      (returns fun vs t =>
        (∃ result, vs = [u64 result] ∧ EndpointGuarantee h a before.state.mem begin finish result) ∧
        Effect h.fn before t (fun _ => False)) := by
  cases h
  · exact helpers.ident_end before begin finish
  · exact helpers.vendor_end before begin finish

 theorem endpoint_call_checked (h : EndpointHelper) (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (dst arg0 arg1 : Name) (site : Site) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .int .w64 .unsigned .size) (dstBound : target.cell < c.state.nextCell)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) (src : Source a c)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : callRank h.fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank h.fn.name < callRank caller.frame.function) :
    ∃ t result, Checked lexerS3 a
      (.call [dst] h.fn.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site)
      c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.frame.read t.state dst = .ok (u64 result) ∧
      EndpointGuarantee h a c.state.mem begin finish result ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      c.state.nextCell+h.fn.locals.length ≤ t.state.nextCell ∧
      (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
      (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
      (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
        ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False) := by
  let entry := { endpointCallee h a c dst begin finish with todo := [] }
  have prepared : prepareCall lexerS3 c [dst] h.fn.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok { entry with todo := .stmt h.fn.body :: entry.todo } :=
    endpoint_call_prepared h a c dst arg0 arg1 begin finish destination type read0 read1 src bounds currentRank callerRanks
  let post : Assertion := fun t => ∃ result,
    t.frame = c.frame ∧ t.callers = c.callers ∧
    t.frame.read t.state dst = .ok (u64 result) ∧ EndpointGuarantee h a c.state.mem begin finish result ∧
    t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
    c.state.nextCell+h.fn.locals.length ≤ t.state.nextCell ∧
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
    (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
      ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False)
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary lexerS3 a c entry h.fn
    [dst] h.fn.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site
    (fun t => t.frame.function = h.fn.name ∧ Entry h.fn entry t ∧ Source a t ∧
      begin ≤ finish ∧ finish ≤ a.n ∧ Inputs t [(h.first,u64 begin),(h.last,u64 finish)])
    (fun vs t => (∃ result, vs = [u64 result] ∧ EndpointGuarantee h a entry.state.mem begin finish result) ∧
      Effect h.fn entry t (fun _ => False)) post prepared
    (endpoint_summary helpers h entry begin finish h.fn (endpoint_lookup h))
    ⟨rfl,⟨rfl,endpoint_ready h a c dst begin finish fresh currentRank callerRanks⟩,
      endpoint_source (dst := dst) h src,ordered,finishBound,endpoint_inputs h a c dst begin finish⟩
    (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨⟨result,rfl,guarantee⟩,effect⟩
      rcases effect with ⟨frame,callers,next,future,bytes,initialized,cells,params,trace⟩
      let value := u64 result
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
          rw [frame]; change _ = h.fn.results.length; rw [endpoint_results]; rfl
        have typed : (t.frame.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true := by
          rw [frame]; change (h.fn.results.zip [value]).all _ = true; rw [endpoint_results]; rfl
        have hr := return_frame t.frame (⟨c.frame,c.todo,[dst]⟩ : Caller) c.callers t.state
          (t.state.setCell target.cell value) rest [value] arity typed assigned
        simpa only [callers,entry,endpointCallee] using hr
      have returned := step_return lexerS3 { t with todo := rest } es [value] (.next resumed) values returnOk
      have stepReturn : step lexerS3 t = .next resumed := by simpa only [←pending] using returned
      refine ⟨resumed,stepReturn,Or.inl rfl,?_,rfl,rfl,result,rfl,rfl,?_,guarantee,mem,init,next,?_,?_,trace⟩
      · simpa only [resumed,State.setCell,mem] using immutable_refl lexerS3 a c.state.mem
      · exact read_setCell_same destination
      · intro cell lower
        change t.state.nextCell ≤ cell at lower
        have ne : cell ≠ target.cell := by
          have lowerNext : c.state.nextCell+h.fn.locals.length ≤ t.state.nextCell := next
          omega
        simpa only [resumed,State.setCell,if_neg ne] using future cell lower
      · intro cell old notDestination
        have outside : ∀ binding ∈ entry.frame.bindings, binding.cell ≠ cell := by
          intro binding member
          have lower := (shifted_bounds h.fn.locals c.state.nextCell binding member).2.2
          omega
        have preserved := cells cell (by change cell < c.state.nextCell+h.fn.locals.length; omega) outside
        change (t.state.setCell target.cell value).cells cell = c.state.cells cell
        simp only [State.setCell,if_neg notDestination]
        exact preserved.trans (by
          change (if cell = c.state.nextCell+1 then some (u64 finish) else
            if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = _
          rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]))
  obtain ⟨result,properties⟩ := hpost
  exact ⟨resumed,result,checked,properties⟩

#print axioms endpoint_summary
#print axioms endpoint_call_checked
end Validator.Showcase.FragmentV1.Lexer
