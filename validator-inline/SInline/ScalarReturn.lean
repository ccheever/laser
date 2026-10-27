import SInline.SourceCall
import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] A scalar helper's fresh private homes cannot change old caller
reads. Its one typed result is assigned only after the helper-local return.
This works with arbitrary caller continuations and differing allocation counts.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — expose the real scalar call and return once for helper comparisons.
-/
namespace SInline.ScalarReturn
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.Callee Lower.FragmentV1.Simulation.Frames

 theorem call (p : Program) (a : EntryInput) (fn : Function) (caller base : Config)
    (setup : CallSetup p fn caller base) (lookup : p.function setup.name = .ok fn)
    (dst : Name) (destination : setup.destinations = [dst]) (binding : Binding)
    (found : caller.frame.binding dst = .ok binding)
    (value : Value) (accepted : binding.decl.ty.accepts value = true)
    (arity : fn.results.length = 1)
    (typed : (fn.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true)
    (distinct : CellDistinct caller.frame)
    (bounds : ∀ b ∈ caller.frame.bindings, b.cell < caller.state.nextCell)
    (privateHomes : ∀ b ∈ base.frame.bindings, caller.state.nextCell ≤ b.cell)
    (preparedCells : ∀ cell, cell < caller.state.nextCell → base.state.cells cell = caller.state.cells cell)
    (checked : Checked p a fn.body base .returned [value] stopped)
    (effect : Effect fn base stopped (fun _ => False)) :
    ∃ resumed, Nonempty (Prefix p a caller resumed) ∧
      resumed.frame = caller.frame ∧ resumed.todo = setup.rest ∧ resumed.callers = caller.callers ∧
      resumed.frame.read resumed.state dst = .ok value ∧
      (∀ n, n ≠ dst → resumed.frame.read resumed.state n = caller.frame.read caller.state n) ∧
      resumed.state.mem = caller.state.mem ∧ resumed.state.initialized = caller.state.initialized := by
  obtain ⟨preparedMem,preparedInit,_preparedLog,_actual,looked,preparedNext,_function,results,_todo,callers⟩ :=
    prepareCall_preserves p {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
      setup.destinations setup.name setup.arguments setup.prepared
  rw [lookup] at looked
  cases looked
  have frame : stopped.frame = base.frame := effect.1
  have stoppedCallers : stopped.callers = ⟨caller.frame,setup.rest,[dst]⟩::caller.callers := by
    simpa only [destination] using (checked_callers checked).trans callers
  let resumed : Config := ⟨stopped.state.setCell binding.cell value,caller.frame,setup.rest,caller.callers⟩
  have written : caller.frame.write stopped.state dst value = .ok (stopped.state.setCell binding.cell value) := by
    simp only [Frame.write,found,accepted,↓reduceIte,Bind.bind,Except.bind]; rfl
  have assigned : assignValues caller.frame stopped.state [dst] [value] =
      .ok (stopped.state.setCell binding.cell value) := by
    simp only [assignValues,written,Bind.bind,Except.bind]; rfl
  have returned : returnValues stopped [value] = .ok (.next resumed) := by
    have step_ := return_frame stopped.frame ⟨caller.frame,setup.rest,[dst]⟩ caller.callers stopped.state
      (stopped.state.setCell binding.cell value) stopped.todo [value]
      (by rw [frame,results,arity]; rfl) (by rw [frame,results]; exact typed) assigned
    change returnValues {stopped with callers := ⟨caller.frame,setup.rest,[dst]⟩::caller.callers} [value] = _ at step_
    rw [←stoppedCallers] at step_
    exact step_
  have keepCells : ∀ cell, cell < caller.state.nextCell → cell ≠ binding.cell →
      resumed.state.cells cell = caller.state.cells cell := by
    intro cell old different
    change (if cell = binding.cell then some value else stopped.state.cells cell) = _
    rw [if_neg different]
    have baseLower : caller.state.nextCell ≤ base.state.nextCell := by
      change base.state.nextCell = caller.state.nextCell+fn.locals.length at preparedNext
      omega
    have outside : ∀ b ∈ base.frame.bindings, b.cell ≠ cell := by
      intro b member
      have lower := privateHomes b member
      omega
    exact (effect.2.2.2.2.2.2.1 cell (by omega) outside).trans (preparedCells cell old)
  have memory : stopped.state.mem = base.state.mem := by
    funext address
    exact (effect.2.2.2.2.1 address (by simp)).1
  have initialized : stopped.state.initialized = base.state.initialized := by
    funext address
    exact (effect.2.2.2.2.1 address (by simp)).2
  exact ⟨resumed,call_prefix setup checked.segment checked.safe checked.immutable returned,rfl,rfl,rfl,
    read_setCell_same found,
    fun n different => read_preserved_except distinct bounds found rfl keepCells different,
    memory.trans preparedMem,initialized.trans preparedInit⟩

#print axioms call
end SInline.ScalarReturn
