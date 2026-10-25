import Validator.Showcase.LexerCore.FrameReadyTwo

/-!
[observed] Closed metadata certificates for the two source endpoint helpers.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — frozen helper frame layouts.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

deriving instance DecidableEq for Binding

inductive EndpointHelper where
  | ident | vendor
  deriving DecidableEq

def EndpointHelper.fn : EndpointHelper → Function
  | .ident => LaserFragment.fn_945
  | .vendor => LaserFragment.fn_949

def EndpointHelper.first : EndpointHelper → Name
  | .ident => "start@811"
  | .vendor => "start@3890"

def EndpointHelper.last : EndpointHelper → Name
  | .ident => "limit@824"
  | .vendor => "limit@3903"

 theorem endpoint_allocation (h : EndpointHelper) :
    allocatedBindings 0 h.fn.locals = indexedBindings h.fn.locals := by
  cases h <;> decide

 theorem endpoint_unique (h : EndpointHelper) : distinct (h.fn.locals.map (·.name)) = true := by
  cases h <;> decide

 theorem endpoint_locals_valid (h : EndpointHelper) : h.fn.locals.all (·.ty.valid) = true := by
  cases h <;> decide

 theorem endpoint_results (h : EndpointHelper) : h.fn.results = [.int .w64 .unsigned .size] := by
  cases h <;> rfl

 theorem endpoint_params (h : EndpointHelper) :
    h.fn.params = [.buffer ⟨"b","u8",false⟩,.value h.first,.value h.last] := by
  cases h <;> rfl

 theorem endpoint_lookup (h : EndpointHelper) : lexerS3.function h.fn.name = .ok h.fn := by
  cases h <;> rfl

 theorem endpoint_first_binding (h : EndpointHelper) (base : Nat) (buffers : List Buffer) :
    (Frame.mk h.fn.name ((indexedBindings h.fn.locals).map (shiftBinding base)) buffers h.fn.results).binding h.first =
      .ok ⟨⟨h.first,.int .w64 .unsigned .size,h.first⟩,base,base⟩ := by
  cases h <;> rfl

 theorem endpoint_last_binding (h : EndpointHelper) (base : Nat) (buffers : List Buffer) :
    (Frame.mk h.fn.name ((indexedBindings h.fn.locals).map (shiftBinding base)) buffers h.fn.results).binding h.last =
      .ok ⟨⟨h.last,.int .w64 .unsigned .size,h.last⟩,base+1,base+1⟩ := by
  cases h <;> rfl

#print axioms endpoint_allocation
end Validator.Showcase.FragmentV1.Lexer
