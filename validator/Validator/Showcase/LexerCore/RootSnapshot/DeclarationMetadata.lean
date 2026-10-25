import Validator.Showcase.LexerCore.FrameReadyTwo
import Validator.Showcase.LexerCore.EndpointMetadata

/-! [inferred] Two copied size arguments and one Boolean declaration result.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual declaration-helper metadata.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot.Declaration
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
abbrev fn := LaserFragment.fn_948
def first : Name := "start@2849"
def last : Name := "limit@2862"
theorem decl_lookup : lexerS3.function fn.name = .ok fn := rfl
theorem decl_unique : distinct (fn.locals.map (·.name)) = true := by decide
theorem decl_locals_valid : fn.locals.all (·.ty.valid) = true := by decide
theorem decl_results : fn.results = [.bool] := rfl
theorem decl_params : fn.params = [.buffer ⟨"b","u8",false⟩,.value first,.value last] := rfl
theorem decl_allocation : allocatedBindings 0 fn.locals = indexedBindings fn.locals := by decide
theorem decl_first_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding base)) buffers fn.results).binding first =
      .ok ⟨⟨first,.int .w64 .unsigned .size,first⟩,base,base⟩ := rfl
theorem decl_last_binding (base : Nat) (buffers : List Buffer) :
    (Frame.mk fn.name ((indexedBindings fn.locals).map (shiftBinding base)) buffers fn.results).binding last =
      .ok ⟨⟨last,.int .w64 .unsigned .size,last⟩,base+1,base+1⟩ := rfl
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot.Declaration
