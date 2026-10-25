import Validator.Lower.FragmentV1.Simulation.Statements.Data.RegisterWrite
import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[inferred] Bridge the compiler's selected home and the interpreter's selected
binding, then execute the assignment at any related expression endpoint.
-- @ref LLP 0002.003#34-producers — execute the exact home chosen by the certificate lookup.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem writeHome_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (ctx : Certificate.Context) (context : ContextAt p image ir ctx)
    (name : Name) (home : Home) (selected : Certificate.contextHome ctx name = .ok home)
    (value : Value) (state : State) (written : ir.frame.write ir.state name value = .ok state)
    (valueAt : s.machine.x 0 = valueBits value)
    (located : Word.Located image (compactWriteHome ctx.frame home 0) s) :
    Word.Segment image s (Word.execute (compactWriteHome ctx.frame home 0) s) ∧
      DataRel p image a {ir with state} (Word.execute (compactWriteHome ctx.frame home 0) s) := by
  obtain ⟨binding, _, hb, bindingName, typed, stateEq⟩ := Simulation.Frames.write_effect ir.frame ir.state state name value written
  obtain ⟨hm, homeName⟩ := Simulation.Expressions.contextHome_member p image ir ctx context name home selected
  obtain ⟨pc, related⟩ := data
  obtain ⟨layout, hl, function, bindings, _⟩ := related.current
  have sameLayout := layout_unique p candidate image static layout ctx.frame hl context.2.2.2.2.1
    (function.trans context.2.2.2.2.2.1.symm)
  subst layout
  obtain ⟨actual, ham, haname, haty, _, _⟩ := bindings binding hb
  have sameHome := home_name_unique p candidate image static ir ir.frame related.frameShape.1
    ctx.frame context.2.2.2.2.1 function actual home ham hm (haname.trans (bindingName.trans homeName.symm))
  subst actual
  have selectedName : home.name = binding.decl.name := homeName.trans bindingName.symm
  have data : DataRel p image a ir s := ⟨pc, related⟩
  rw [stateEq]
  change Word.Segment image s _ ∧ DataRel p image a (withCell ir binding.cell value) _
  cases indirect : home.indirect with
  | true =>
    exact encoded_memory_write p candidate image static a ir s data ctx.frame context.2.2.2.2.1 function
      bindings binding hb home hm selectedName haty value typed valueAt (Or.inl indirect) located
  | false =>
    cases register : home.register with
    | none =>
      exact encoded_memory_write p candidate image static a ir s data ctx.frame context.2.2.2.2.1 function
        bindings binding hb home hm selectedName haty value typed valueAt (Or.inr register) located
    | some r =>
      exact encoded_register_write p candidate image static a ir s data ctx.frame context.2.2.2.2.1 function
        bindings binding hb home hm selectedName haty value typed valueAt r register located

#print axioms writeHome_correct
end Validator.Lower.FragmentV1.Simulation.Statements.Data
