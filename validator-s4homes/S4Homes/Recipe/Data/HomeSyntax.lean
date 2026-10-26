import S4Homes.Recipe.Transport
import S4Homes.R3.HomeTransport

/-!
[observed] Wide-home writes ignore the operand flags. The incumbent's proved
instruction recipe therefore transports by option erasure alone.
-- @ref LLP 0002.003#118-s4-the-route — reuse first-write semantics through exact home-code transport.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open Showcase.FragmentV1
set_option Elab.async false

theorem atomic_writeHome_recipe (frame : FunctionFrame) (home : Home) :
    R3.ActionCode (writeHome atomicWide frame home 0) (R3.writeHomeCode frame home) := by
  rw [writeHome_options atomicWide (by rfl)]
  exact R3.writeHome_recipe frame home

#print axioms atomic_writeHome_recipe
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
