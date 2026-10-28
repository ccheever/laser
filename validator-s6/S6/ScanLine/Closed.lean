import S6.ScanLine.Normal
import S6.JointHelpers

/-!
[observed] The helper lane supplies all required pairs, including emit_fields
at the actual source Scope. [inferred] Instantiating that bundle closes scan_line
without changing the frozen joint interface or restricting either caller stack.
-- @ref LLP 0002.003.001#8-the-s6-pilot — unconditional helper-to-scan composition.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Pilot

theorem callees_of_helpers (helpers : Joint.HelpersReady) : Callees :=
  ⟨⟨helpers.atNormal,helpers.atTrap⟩,
    ⟨helpers.digitNormal,helpers.digitTrap⟩,
    ⟨helpers.emitFieldsNormal,helpers.emitFieldsTrap⟩,
    ⟨helpers.hexNormal,helpers.hexTrap⟩,
    ⟨helpers.identEndNormal,helpers.identEndTrap⟩,
    ⟨helpers.letterNormal,helpers.letterTrap⟩,
    ⟨helpers.numberOverflowsNormal,helpers.numberOverflowsTrap⟩,
    ⟨helpers.punctNormal,helpers.punctTrap⟩,
    ⟨helpers.spaceNormal,helpers.spaceTrap⟩,
    ⟨helpers.templateEndNormal,helpers.templateEndTrap⟩,
    ⟨helpers.vendorEndNormal,helpers.vendorEndTrap⟩,
    ⟨helpers.wordNormal,helpers.wordTrap⟩⟩

theorem callees_ready : Callees := callees_of_helpers Joint.helpers_ready

theorem scan_line_normal_closed : Joint.Normal scanLineFn scanLine ScanLineEntry :=
  scan_line_normal callees_ready

theorem scan_line_trap_closed : Joint.Trap scanLineFn scanLine ScanLineEntry :=
  scan_line_trap callees_ready

#print axioms callees_ready
#print axioms scan_line_normal_closed
#print axioms scan_line_trap_closed
end S6.ScanLine
