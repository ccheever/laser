import Validator.Showcase.LexerLeaf.Scanners.TemplateCommon

/-!
[inferred] Void mutable helpers resume callers through the frozen summary rule.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame initialization by summarized calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem void_call (c callee : Config) (fn : Function) (name : Name) (args : List CallArg) (site : Site)
    (pre : Assertion) (Q : Assertion) (prepared : prepareCall lexerS3 c [] name args = .ok {callee with todo := [.stmt fn.body]})
    (empty : callee.todo = []) (admitted : pre callee)
    (summary : Triple lexerS3 a pre fn.body (returns fun vs t =>
      vs = [] ∧ Effect fn callee t writes ∧ Q t))
    (entryMem : callee.state.mem = c.state.mem) (entryInit : callee.state.initialized = c.state.initialized)
    (entryAccess : callee.state.accesses = c.state.accesses) (entryGrows : c.state.nextCell ≤ callee.state.nextCell)
    (entryCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell)
    (calleeBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell)
    (calleeCallers : callee.callers = ⟨c.frame,c.todo,[]⟩ :: c.callers) (calleeResults : callee.frame.results = [])
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    ∃ last resumed, Checked lexerS3 a (.call [] name args site) c .normal [] resumed ∧
      Effect fn callee last writes ∧ Q last ∧ resumed.frame = c.frame ∧
      AllocEffect lexerS3 a readonly writes c.frame c.state resumed.state ∧ resumed.state = last.state := by
  let post : Assertion := fun resumed => ∃ last, Effect fn callee last writes ∧ Q last ∧
    resumed = {state := last.state,frame := c.frame,todo := c.todo,callers := c.callers}
  have prepared' : prepareCall lexerS3 c [] name args = .ok {callee with todo := .stmt fn.body :: callee.todo} := by
    simpa only [empty] using prepared
  obtain ⟨n,resumed,path,safe,immutable,hpost⟩ := call_summary_rule lexerS3 a c callee fn [] name args site _ _ post
    prepared' (with_pending_return summary) admitted (Or.inl entryAccess)
    (by rw [entryMem]; exact immutable_refl _ _ _) (by
      intro vs last hlast
      rcases hlast with ⟨⟨rfl,effect,hQ⟩,pending⟩
      let resumed : Config := {state := last.state,frame := c.frame,todo := c.todo,callers := c.callers}
      have ret : returnValues last [] = .ok (.next resumed) := by
        simp [returnValues,effect.1,effect.2.1,calleeCallers,calleeResults,assignValues,
          Bind.bind,Except.bind,Pure.pure,Except.pure,resumed]
      exact ⟨resumed,step_pending_return pending ret,Or.inl rfl,immutable_refl _ _ _,last,effect,hQ,rfl⟩)
  obtain ⟨last,effect,hQ,rfl⟩ := hpost
  have cells : ∀ cell, cell < c.state.nextCell → last.state.cells cell = c.state.cells cell := by
    intro cell hc
    rw [effect.2.2.2.2.2.2.1 cell (Nat.lt_of_lt_of_le hc entryGrows) (by
      intro b hb; have := calleeBounds b hb; omega)]
    exact entryCells cell hc
  refine ⟨last,_,⟨n,.normal path rfl rfl,safe,immutable⟩,effect,hQ,rfl,?_,rfl⟩
  refine ⟨Nat.le_trans entryGrows effect.2.2.1,(fun cell hc _ => cells cell hc),?_,?_,?_,immutable⟩
  · intro name _
    exact read_old_cells bounds cells name
  · intro _ _
    exact effect.2.2.2.1
  · simpa only [ByteEffect,entryMem,entryInit,entryAccess] using byteEffect_of_effect effect

#print axioms void_call
end Validator.Showcase.FragmentV1.Lexer.Scanners
