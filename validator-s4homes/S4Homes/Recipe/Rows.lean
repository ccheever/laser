import S4Homes.Recipe.Expressions
import S4Homes.Recipe.CallRows.CallEntry
import S4Homes.Recipe.CallRows.ReturnResume
import S4Homes.Recipe.Data
import S4Homes.Recipe.Fallthrough
import S4Homes.Recipe.Jumps
import S4Homes.Recipe.Structural
import S4Homes.Recipe.Tests
import S4Homes.Recipe.R4Rows
import S4Homes.Recipe.QRet.Assembly

/-!
[observed] Every recipe row is closed for any program that `atomicWide`
compiles; this assembles them from the compilation fact alone.
-- @ref LLP 0002.003#118-s4-the-route — the recipe layer reuses the proved nozeroWide rows.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1
set_option Elab.async false

theorem rows_of_compile (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    Rows atomicWide p candidate image :=
  have h := static_of_compile atomicWide p candidate image compiled
  QRet.rows_of_remaining p candidate image h home_laws
    (expression_correct_of_compile p candidate image compiled)
    (CallRows.call_entry p candidate image h home_laws)
    (CallRows.return_resume p candidate image h home_laws)
    (data_steps p candidate image h home_laws)
    (fallthrough p candidate image h home_laws)
    (jump_steps p candidate image h home_laws)
    (structural_steps p candidate image h home_laws)
    (test_steps p candidate image h home_laws)
    (ingress_syntax p candidate image compiled)
    (terminal p candidate image compiled)

#print axioms rows_of_compile
end Validator.Lower.FragmentV1.S4Homes.Recipe
