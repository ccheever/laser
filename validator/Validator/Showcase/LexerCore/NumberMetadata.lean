import Validator.Showcase.LexerCore.EndpointMetadata

/-!
[observed] Closed frame metadata of number_overflows in the frozen IR.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — caller-side numeric helper metadata.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

 theorem number_allocation :
    allocatedBindings 0 LaserFragment.fn_938.locals = indexedBindings LaserFragment.fn_938.locals := by
  decide

 theorem number_unique : distinct (LaserFragment.fn_938.locals.map (·.name)) = true := by
  decide

 theorem number_locals_valid : LaserFragment.fn_938.locals.all (·.ty.valid) = true := by
  decide

 theorem number_results : LaserFragment.fn_938.results = [.bool] := by
  rfl

 theorem number_params :
    LaserFragment.fn_938.params = [.buffer ⟨"b","u8",false⟩,.value "begin@4894",.value "end@4907"] := by
  rfl

 theorem number_lookup : lexerS3.function LaserFragment.fn_938.name = .ok LaserFragment.fn_938 := by
  rfl

 theorem number_first_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk LaserFragment.fn_938.name ((indexedBindings LaserFragment.fn_938.locals).map (shiftBinding base)) buffers LaserFragment.fn_938.results).binding "begin@4894" =
      .ok ⟨⟨"begin@4894",.int .w64 .unsigned .size,"begin@4894"⟩,base,base⟩ := by
  rfl

 theorem number_last_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk LaserFragment.fn_938.name ((indexedBindings LaserFragment.fn_938.locals).map (shiftBinding base)) buffers LaserFragment.fn_938.results).binding "end@4907" =
      .ok ⟨⟨"end@4907",.int .w64 .unsigned .size,"end@4907"⟩,base+1,base+1⟩ := by
  rfl


#print axioms number_allocation
end Validator.Showcase.FragmentV1.Lexer
