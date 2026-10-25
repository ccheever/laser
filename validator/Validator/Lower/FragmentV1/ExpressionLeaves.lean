import Validator.Lower.FragmentV1.Expressions

/-!
[inferred] Connect recursive register leaves to BindingRel and actual IR
reads. Home/descriptor lookup uniqueness is kept explicit until the stronger
runtime-frame invariant is available.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — expression inputs come from related cells.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Expression

theorem read_binding (frame : Frame) (ir : Showcase.FragmentV1.State) (name : Name) (value : Value)
    (h : frame.read ir name = .ok value) :
    ∃ binding ∈ frame.bindings, binding.decl.name = name ∧ ir.cells binding.cell = some value := by
  cases hf : frame.bindings.find? (·.decl.name == name) with
  | none => simp [Frame.read, Frame.binding, hf, Option.toExcept, bind, Except.bind] at h
  | some binding =>
    have hm := List.mem_of_find?_eq_some hf
    have hn := List.find?_some hf
    have he : ir.cells binding.cell = some value := by
      cases hc : ir.cells binding.cell <;>
        simp_all [Frame.read, Frame.binding, Option.toExcept, pure, bind, Except.bind, Except.pure]
    exact ⟨binding, hm, by simpa only [beq_iff_eq] using hn, he⟩

theorem register_input (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame)
    (name : Name) (value : Value) (r : Fin 31)
    (h : BindingRel image a ir s frame layout true)
    (hr : frame.read ir.state name = .ok value)
    (hh : ∀ home ∈ layout.homes, home.name = name → home.register = some r ∧ home.indirect = false) :
    s.machine.x r = valueBits value := by
  obtain ⟨binding, hb, hn, hv⟩ := read_binding frame ir.state name value hr
  obtain ⟨home, hm, hname, _, _, hvalue⟩ := h binding hb
  have he := hh home hm (hname.trans hn)
  have hbit := (hvalue value hv).2
  simpa only [he.1, he.2, Option.isSome_some, Bool.not_false, Bool.and_true,
    ite_true, Option.getD_some] using hbit

#print axioms read_binding
#print axioms register_input
end Expression
end Validator.Lower.FragmentV1
