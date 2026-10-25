import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part06

/-!
[observed] Closed declaration and allocation certificates for the frozen scan.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — evaluate fixed metadata once, independently of alias proofs.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false
 theorem scan_allocation : allocatedBindings 0 LaserFragment.fn_934.locals =
    indexedBindings LaserFragment.fn_934.locals := by
  simpa only [allocationPrefix,allocatedBindings,
    List.take_of_length_le (show LaserFragment.fn_934.locals.zipIdx.length ≤ 455 from by decide),
    List.take_of_length_le (show (indexedBindings LaserFragment.fn_934.locals).length ≤ 455 from by decide)]
    using allocation455
 theorem scan_unique : distinct (LaserFragment.fn_934.locals.map (·.name)) = true := by decide
 theorem scan_locals_valid : LaserFragment.fn_934.locals.all (·.ty.valid) = true := by decide
 theorem scan_results : LaserFragment.fn_934.results = [.int .w32 .unsigned .machine] := rfl
 theorem scan_lookup : lexerS3.function "scan_line" = .ok LaserFragment.fn_934 := rfl
 theorem scan_params : LaserFragment.fn_934.params =
    [.buffer ⟨"b","u8",false⟩,.value "end@1289",.value "start@1300",
      .inout (LexState.names "s@1319"),.buffer ⟨"toks","Token",true⟩,.inout ["bad_col@1360"]] := rfl
 theorem scan_length : LaserFragment.fn_934.locals.length = 455 := rfl

 theorem scan_param_index : ∀ b ∈ indexedBindings LaserFragment.fn_934.locals,
    (b.cell < 11 ↔ b.decl.name ∈ LaserFragment.fn_934.params.flatMap paramNames) := by decide

 theorem scan_value_type : ∀ b ∈ indexedBindings LaserFragment.fn_934.locals,
    b.cell < 2 → b.decl.ty = .int .w64 .unsigned .size := by decide


#print axioms scan_allocation
#print axioms scan_param_index
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
