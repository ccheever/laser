import Validator.Showcase.LexerLeaf.Scanners.Common

/-!
[inferred] One-result read-only summaries resume the exact caller allocation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compositional summarized calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem read_call {α : Type} (c callee : Config) (fn : Function) (dst name : Name)
    (args : List CallArg) (site : Site) (value : α → Value) (Q : α → Prop) (ty : Ty)
    (pre : Assertion) (prepared : prepareCall lexerS3 c [dst] name args = .ok {callee with todo := [.stmt fn.body]})
    (empty : callee.todo = []) (admitted : pre callee)
    (summary : Triple lexerS3 a pre fn.body (returns fun vs t => ∃ result,
      vs = [value result] ∧ Q result ∧ Effect fn callee t (fun _ => False)))
    (entryMem : callee.state.mem = c.state.mem) (entryInit : callee.state.initialized = c.state.initialized)
    (entryAccess : callee.state.accesses = c.state.accesses) (entryGrows : c.state.nextCell ≤ callee.state.nextCell)
    (entryCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell)
    (calleeBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell)
    (calleeCallers : callee.callers = ⟨c.frame,c.todo,[dst]⟩ :: c.callers)
    (calleeResults : callee.frame.results = [ty]) (typed : ∀ result, ty.accepts (value result) = true)
    (distinct : CellDistinct c.frame) (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (bd : Binding) (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = ty)
    (unprotected : dst ∉ readonly) :
    ∃ result t, Checked lexerS3 a (.call [dst] name args site) c .normal [] t ∧ Q result ∧
      t.frame = c.frame ∧ AllocReadEffect readonly c.frame c.state t.state ∧
      c.frame.read t.state dst = .ok (value result) ∧
      (∀ n, n ≠ dst → c.frame.read t.state n = c.frame.read c.state n) := by
  let post : Assertion := fun resumed => ∃ result last,
    Q result ∧ Effect fn callee last (fun _ => False) ∧
    resumed = {state := last.state.setCell bd.cell (value result),frame := c.frame,todo := c.todo,callers := c.callers}
  have summary' := with_pending_return summary
  have prepared' : prepareCall lexerS3 c [dst] name args = .ok {callee with todo := .stmt fn.body :: callee.todo} := by
    simpa only [empty] using prepared
  obtain ⟨n,resumed,path,safe,immutable,hpost⟩ := call_summary_rule lexerS3 a c callee fn [dst] name args site _ _ post
    prepared' summary' admitted (Or.inl entryAccess) (by rw [entryMem]; exact immutable_refl _ _ _) (by
      intro vs last hlast
      rcases hlast with ⟨⟨result,rfl,hQ,effect⟩,pending⟩
      let resumed : Config :=
        {state := last.state.setCell bd.cell (value result),frame := c.frame,todo := c.todo,callers := c.callers}
      have ret : returnValues last [value result] = .ok (.next resumed) := by
        simp [returnValues,effect.1,effect.2.1,calleeCallers,calleeResults,typed,assignValues,
          Frame.write,hdst,htype,Bind.bind,Except.bind,Pure.pure,Except.pure,resumed]
      exact ⟨resumed,step_pending_return pending ret,Or.inl rfl,immutable_refl _ _ _,result,last,hQ,effect,rfl⟩)
  obtain ⟨result,last,hQ,effect,rfl⟩ := hpost
  have cells : ∀ cell, cell < c.state.nextCell → last.state.cells cell = c.state.cells cell := by
    intro cell hc
    rw [effect.2.2.2.2.2.2.1 cell (Nat.lt_of_lt_of_le hc entryGrows) (by
      intro b hb; have := calleeBounds b hb; omega)]
    exact entryCells cell hc
  have reads : ∀ n, c.frame.read last.state n = c.frame.read c.state n := read_old_cells bounds cells
  have allOther : ∀ n, n ≠ dst → c.frame.read (last.state.setCell bd.cell (value result)) n = c.frame.read c.state n := by
    intro n hn
    exact (read_setCell_other distinct hdst hn).trans (reads n)
  have mem : last.state.mem = c.state.mem := by
    funext addr
    exact ((effect.2.2.2.2.1 addr (by simp)).1).trans (congrFun entryMem addr)
  have init : last.state.initialized = c.state.initialized := by
    funext addr
    exact ((effect.2.2.2.2.1 addr (by simp)).2).trans (congrFun entryInit addr)
  have grows : c.state.nextCell ≤ last.state.nextCell := Nat.le_trans entryGrows effect.2.2.1
  refine ⟨result,_,⟨n,.normal path rfl rfl,safe,immutable⟩,hQ,rfl,?_,read_setCell_same hdst,allOther⟩
  refine ⟨grows,mem,init,?_,?_,?_,?_⟩
  · intro cell hc ho
    have ne := (ho bd (binding_member hdst)).symm
    simp only [State.setCell,ne,↓reduceIte]
    exact cells cell hc
  · intro n hn
    exact allOther n (by intro he; subst n; exact unprotected hn)
  · intro _ _ cell hc
    change last.state.nextCell ≤ cell at hc
    have hb : bd.cell < last.state.nextCell := Nat.lt_of_lt_of_le (bounds bd (binding_member hdst)) grows
    simp only [State.setCell]
    rw [if_neg (by omega)]
    exact effect.2.2.2.1 cell hc
  · obtain ⟨delta,hd,hr⟩ := effect.2.2.2.2.2.2.2.2
    refine ⟨delta,by simpa only [State.setCell,entryAccess] using hd,?_⟩
    intro e he hw
    by_cases hn : e.bytes = 0
    · exact hn
    · exact False.elim (hr e he hw 0 (by omega))

#print axioms read_call
end Validator.Showcase.FragmentV1.Lexer.Scanners
