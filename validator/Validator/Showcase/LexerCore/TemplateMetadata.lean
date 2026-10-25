import Validator.Showcase.LexerCore.EndpointMetadata

/-!
[observed] Closed frame metadata of template_overflows in the frozen IR.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — caller-side numeric helper metadata.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

 theorem template_allocation :
    allocatedBindings 0 LaserFragment.fn_947.locals = indexedBindings LaserFragment.fn_947.locals := by
  decide

 theorem template_unique : distinct (LaserFragment.fn_947.locals.map (·.name)) = true := by
  decide

 theorem template_locals_valid : LaserFragment.fn_947.locals.all (·.ty.valid) = true := by
  decide

 theorem template_results : LaserFragment.fn_947.results = [.bool,.int .w64 .unsigned .size] := by
  rfl

 theorem template_params :
    LaserFragment.fn_947.params = [.buffer ⟨"b","u8",false⟩,.value "start@1450",.value "limit@1463",.value "scratch@1476",.buffer ⟨"toks","Token",true⟩] := by
  rfl

 theorem template_lookup : lexerS3.function LaserFragment.fn_947.name = .ok LaserFragment.fn_947 := by
  rfl

 theorem template_first_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk "template_end" ((indexedBindings LaserFragment.fn_947.locals).map (shiftBinding base)) buffers LaserFragment.fn_947.results).binding "start@1450" =
      .ok ⟨⟨"start@1450",.int .w64 .unsigned .size,"start@1450"⟩,base,base⟩ := by
  rfl

 theorem template_last_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk "template_end" ((indexedBindings LaserFragment.fn_947.locals).map (shiftBinding base)) buffers LaserFragment.fn_947.results).binding "limit@1463" =
      .ok ⟨⟨"limit@1463",.int .w64 .unsigned .size,"limit@1463"⟩,base+1,base+1⟩ := by
  rfl


 theorem template_third_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk "template_end" ((indexedBindings LaserFragment.fn_947.locals).map (shiftBinding base)) buffers LaserFragment.fn_947.results).binding "scratch@1476" =
      .ok ⟨⟨"scratch@1476",.int .w64 .unsigned .size,"scratch@1476"⟩,base+2,base+2⟩ := rfl

#print axioms template_allocation
end Validator.Showcase.FragmentV1.Lexer
