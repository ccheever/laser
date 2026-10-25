import Validator.Showcase.LexerCore.StateFacts

/-!
[inferred] Metadata retained while a function executes. Fresh temporaries are
required only by `FrameReady` at entry, so they are absent from this invariant.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve the active frame across scalar updates and calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
variable {c t : Config} {fn : Function} {readonly : List Name}
  {dst name : Name} {target : Binding}

structure LiveFrame (fn : Function) (c : Config) : Prop where
  function : c.frame.function = fn.name
  results : c.frame.results = fn.results
  shape : c.frame.bindings.map (·.decl) = fn.locals
  distinct : CellDistinct c.frame
  bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell ∧ b.root < c.state.nextCell
  roots : ∀ b ∈ c.frame.bindings, ∀ d ∈ c.frame.bindings,
    (b.root = d.root ↔ b.decl.root = d.decl.root)
  fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none
  callers : ∀ caller ∈ c.callers, callRank fn.name < callRank caller.frame.function

 theorem FrameReady.live (h : FrameReady fn c) : LiveFrame fn c := by
  rcases h with ⟨function,results,shape,distinct,bounds,roots,params,temps,fresh,callers⟩
  exact ⟨function,results,shape,distinct,fun b hb => ⟨(bounds b hb).1,(bounds b hb).2.1⟩,
    roots,fresh,callers⟩

 theorem LiveFrame.after (h : LiveFrame fn c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (next : c.state.nextCell ≤ t.state.nextCell)
    (fresh : ∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) : LiveFrame fn t := by
  refine ⟨(congrArg Frame.function frame).trans h.function,by simpa only [frame] using h.results,
    by simpa only [frame] using h.shape,by simpa only [frame] using h.distinct,?_,
    by simpa only [frame] using h.roots,fresh,by simpa only [callers] using h.callers⟩
  intro b hb
  have bound := h.bounds b (by simpa only [frame] using hb)
  exact ⟨by omega,by omega⟩

 theorem LiveFrame.local (h : LiveFrame fn c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : LocalEffect c.frame readonly c.state t.state) :
    LiveFrame fn t := by
  have next := effect.1
  apply h.after frame callers (by omega)
  intro cell lower
  have oldLower : c.state.nextCell ≤ cell := by omega
  have outside : ∀ b ∈ c.frame.bindings, b.cell ≠ cell := by
    intro b hb
    have := (h.bounds b hb).1
    omega
  rw [effect.2.2.2.2.1 cell outside]
  exact h.fresh cell oldLower

/-- A call may allocate fresh cells. An old named read is preserved whenever
its cell differs from the one result destination. -/
theorem read_preserved_except (distinct : CellDistinct c.frame)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (destination : c.frame.binding dst = .ok target)
    (frame : t.frame = c.frame)
    (preserved : ∀ cell, cell < c.state.nextCell → cell ≠ target.cell →
      t.state.cells cell = c.state.cells cell) (other : name ≠ dst) :
    t.frame.read t.state name = c.frame.read c.state name := by
  rw [frame]
  unfold Frame.read
  cases hb : c.frame.binding name with
  | error msg => rfl
  | ok b =>
    have lower := bounds b (binding_member hb)
    have different : b.cell ≠ target.cell := by
      intro same
      have eq := cell_injective distinct (binding_member hb) (binding_member destination) same
      exact other ((binding_name hb).symm.trans ((congrArg (·.decl.name) eq).trans (binding_name destination)))
    simp only [Bind.bind,Except.bind,preserved _ lower different]

end Validator.Showcase.FragmentV1.Lexer
