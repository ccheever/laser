import S4Shape.Callee.SourceReach
import S4Shape.Callee.DescriptorInstances
import S4Shape.Callee.SourceAuthority

-- @ref LLP 0002.003#118-s4-the-route — evaluate bounded source-continuation certificates for the eight unchanged bodies.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem oldActivation_of_owned_decl (ready : FrameReady fn c)
    (lookup : lexerS3.function fn.name = .ok fn)
    (selected : fn.locals.find? (·.name == decl.name) = some decl)
    (owned : Lower.FragmentV1.inoutFormal fn decl.name = false) :
    OldActivation lexerS3 c.frame c.state.nextCell := by
  obtain ⟨b,binding,type⟩ := CoreRules.binding_of_decl ready.2.2.1 selected
  refine ⟨fn,?_,b,CoreRules.binding_member binding,?_,
    (ready.2.2.2.2.1 b (CoreRules.binding_member binding)).1⟩
  · rw [ready.1]
    exact lookup
  · simp only [Frames.owns,type,owned,Bool.not_false]

namespace Round3
theorem punct_continuation : stmtScoped false LaserFragment.fn_951.body = true ∧
    tailReturn LaserFragment.fn_951.body = true := by decide +kernel

theorem punct_oldActivation (ready : FrameReady LaserFragment.fn_951 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"c@5734",.int .w8 .unsigned .machine,"c@5734"⟩) ready (by rfl)
    (show LaserFragment.fn_951.locals.find? (·.name == "c@5734") = some
      ⟨"c@5734",.int .w8 .unsigned .machine,"c@5734"⟩ from rfl) (by decide +kernel)

theorem number_continuation : stmtScoped false LaserFragment.fn_938.body = true ∧
    tailReturn LaserFragment.fn_938.body = true := by decide +kernel

theorem number_oldActivation (ready : FrameReady LaserFragment.fn_938 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"begin@4894",.int .w64 .unsigned .size,"begin@4894"⟩) ready (by rfl)
    (show LaserFragment.fn_938.locals.find? (·.name == "begin@4894") = some
      ⟨"begin@4894",.int .w64 .unsigned .size,"begin@4894"⟩ from rfl) (by decide +kernel)

theorem template_continuation : stmtScoped false LaserFragment.fn_947.body = true ∧
    tailReturn LaserFragment.fn_947.body = true := by decide +kernel

theorem template_oldActivation (ready : FrameReady LaserFragment.fn_947 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"start@1450",.int .w64 .unsigned .size,"start@1450"⟩) ready (by rfl)
    (show LaserFragment.fn_947.locals.find? (·.name == "start@1450") = some
      ⟨"start@1450",.int .w64 .unsigned .size,"start@1450"⟩ from rfl) (by decide +kernel)

theorem trimmed_continuation : stmtScoped false LaserFragment.fn_950.body = true ∧
    tailReturn LaserFragment.fn_950.body = true := by decide +kernel

theorem trimmed_oldActivation (ready : FrameReady LaserFragment.fn_950 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"begin@4967",.int .w64 .unsigned .size,"begin@4967"⟩) ready (by rfl)
    (show LaserFragment.fn_950.locals.find? (·.name == "begin@4967") = some
      ⟨"begin@4967",.int .w64 .unsigned .size,"begin@4967"⟩ from rfl) (by decide +kernel)

theorem declaration_continuation : stmtScoped false LaserFragment.fn_948.body = true ∧
    tailReturn LaserFragment.fn_948.body = true := by decide +kernel

theorem declaration_oldActivation (ready : FrameReady LaserFragment.fn_948 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"start@2849",.int .w64 .unsigned .size,"start@2849"⟩) ready (by rfl)
    (show LaserFragment.fn_948.locals.find? (·.name == "start@2849") = some
      ⟨"start@2849",.int .w64 .unsigned .size,"start@2849"⟩ from rfl) (by decide +kernel)

theorem vendor_continuation : stmtScoped false LaserFragment.fn_949.body = true ∧
    tailReturn LaserFragment.fn_949.body = true := by decide +kernel

theorem scan_continuation : stmtScoped false LaserFragment.fn_934.body = true ∧
    tailReturn LaserFragment.fn_934.body = true := by decide +kernel

theorem root_continuation : stmtScoped false LaserFragment.fn_935.body = true ∧
    tailReturn LaserFragment.fn_935.body = true := by decide +kernel

end Round3
#print axioms Round3.scan_continuation
#print axioms Round3.root_continuation
end S4Shape.Callee
