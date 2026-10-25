import Validator.Showcase.LexerCore.FrameReadyTwo

/-!
[observed] Closed metadata certificates for trimmed_end.
[inferred] The call rule is specialized locally because the shared endpoint enum is frozen.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — frozen helper frame layouts.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000


deriving instance DecidableEq for Binding

inductive TrimHelper where
  | trim
  deriving DecidableEq

def TrimHelper.fn : TrimHelper → Function
  | .trim => LaserFragment.fn_950

def TrimHelper.first : TrimHelper → Name
  | .trim => "begin@4967"

def TrimHelper.last : TrimHelper → Name
  | .trim => "finish@4980"

 theorem trimmed_allocation (h : TrimHelper) :
    allocatedBindings 0 h.fn.locals = indexedBindings h.fn.locals := by
  cases h <;> decide

 theorem trimmed_unique (h : TrimHelper) : distinct (h.fn.locals.map (·.name)) = true := by
  cases h <;> decide

 theorem trimmed_locals_valid (h : TrimHelper) : h.fn.locals.all (·.ty.valid) = true := by
  cases h <;> decide

 theorem trimmed_results (h : TrimHelper) : h.fn.results = [.int .w64 .unsigned .size] := by
  cases h <;> rfl

 theorem trimmed_params (h : TrimHelper) :
    h.fn.params = [.buffer ⟨"b","u8",false⟩,.value h.first,.value h.last] := by
  cases h <;> rfl

 theorem trimmed_lookup (h : TrimHelper) : lexerS3.function h.fn.name = .ok h.fn := by
  cases h <;> rfl

 theorem trimmed_first_binding (h : TrimHelper) (base : Nat) (buffers : List Buffer) :
    (Frame.mk h.fn.name ((indexedBindings h.fn.locals).map (shiftBinding base)) buffers h.fn.results).binding h.first =
      .ok ⟨⟨h.first,.int .w64 .unsigned .size,h.first⟩,base,base⟩ := by
  cases h <;> rfl

 theorem trimmed_last_binding (h : TrimHelper) (base : Nat) (buffers : List Buffer) :
    (Frame.mk h.fn.name ((indexedBindings h.fn.locals).map (shiftBinding base)) buffers h.fn.results).binding h.last =
      .ok ⟨⟨h.last,.int .w64 .unsigned .size,h.last⟩,base+1,base+1⟩ := by
  cases h <;> rfl

#print axioms trimmed_allocation
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
