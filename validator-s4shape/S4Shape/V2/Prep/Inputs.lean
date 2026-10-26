import S4Shape.V2.Prep.Borrows

-- @ref LLP 0002.003#118-s4-the-route — equal copied inputs supply every formal's scalar entry equality.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem common_inputs_formals {fn : Function} {c d : Config} {values : List (Name × Value)} (inputsF : Inputs c values) (inputsV : Inputs d values)
    (present : ∀ name ∈ fn.params.flatMap paramNames, ∃ value, (name,value) ∈ values) :
    ∀ name ∈ fn.params.flatMap paramNames, c.frame.read c.state name = d.frame.read d.state name := by
  intro name member
  obtain ⟨value,listed⟩ := present name member
  exact (inputsF (name,value) listed).trans (inputsV (name,value) listed).symm

end S4Shape.Callee
