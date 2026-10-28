import S6.Helpers.Leaves
import S6.Helpers.Declaration
import S6.Helpers.Trimmed
import S6.Helpers.Vendor
import S6.Helpers.Number
import S6.Helpers.Ident
import S6.Helpers.Emit
import S6.Helpers.Frame
import S6.Helpers.Template
import S6.Helpers.EmitFields

/-!
[inferred] The public helper bundle for scan_line and lex_spans. Every member
uses the frozen entry predicate and the full INTERFACE.md joint. The two
supplementary emit members permit arbitrary source State field order; the
sixteen frozen members and Entry definitions remain unchanged.
-- @ref LLP 0002.003.001#8-the-s6-pilot — one common callee interface for the parallel source-refinement lanes.
-/
namespace S6.Joint
open Validator.Showcase.FragmentV1 S6.Pilot

structure HelpersReady : Prop where
  letterNormal : Normal LaserFragment.fn_939 letter Entry.letter
  letterTrap : Trap LaserFragment.fn_939 letter Entry.letter
  digitNormal : Normal LaserFragment.fn_940 digit Entry.digit
  digitTrap : Trap LaserFragment.fn_940 digit Entry.digit
  hexNormal : Normal LaserFragment.fn_941 hexFn Entry.hex
  hexTrap : Trap LaserFragment.fn_941 hexFn Entry.hex
  spaceNormal : Normal LaserFragment.fn_942 spaceFn Entry.space
  spaceTrap : Trap LaserFragment.fn_942 spaceFn Entry.space
  wordNormal : Normal LaserFragment.fn_943 word Entry.word
  wordTrap : Trap LaserFragment.fn_943 word Entry.word
  atNormal : Normal LaserFragment.fn_944 atFn Entry.«at»
  atTrap : Trap LaserFragment.fn_944 atFn Entry.«at»
  punctNormal : Normal LaserFragment.fn_951 punct Entry.punct
  punctTrap : Trap LaserFragment.fn_951 punct Entry.punct
  thresholdDigitNormal : Normal LaserFragment.fn_937 thresholdDigit Entry.threshold_digit
  thresholdDigitTrap : Trap LaserFragment.fn_937 thresholdDigit Entry.threshold_digit
  declarationNormal : Normal LaserFragment.fn_948 declaration Entry.declaration
  declarationTrap : Trap LaserFragment.fn_948 declaration Entry.declaration
  vendorEndNormal : Normal LaserFragment.fn_949 vendorEnd Entry.vendor_end
  vendorEndTrap : Trap LaserFragment.fn_949 vendorEnd Entry.vendor_end
  trimmedEndNormal : Normal LaserFragment.fn_950 trimmedEnd Entry.trimmed_end
  trimmedEndTrap : Trap LaserFragment.fn_950 trimmedEnd Entry.trimmed_end
  numberOverflowsNormal : Normal LaserFragment.fn_938 numberOverflows Entry.number_overflows
  numberOverflowsTrap : Trap LaserFragment.fn_938 numberOverflows Entry.number_overflows
  identEndNormal : Normal LaserFragment.fn_945 identEnd Entry.ident_end
  identEndTrap : Trap LaserFragment.fn_945 identEnd Entry.ident_end
  emitNormal : Normal LaserFragment.fn_933 emit Entry.emit
  emitTrap : Trap LaserFragment.fn_933 emit Entry.emit
  frameNormal : Normal LaserFragment.fn_946 frame Entry.frame
  frameTrap : Trap LaserFragment.fn_946 frame Entry.frame
  templateEndNormal : Normal LaserFragment.fn_947 templateEnd Entry.template_end
  templateEndTrap : Trap LaserFragment.fn_947 templateEnd Entry.template_end
  emitFieldsNormal : Normal LaserFragment.fn_933 emit Entry.emit_fields
  emitFieldsTrap : Trap LaserFragment.fn_933 emit Entry.emit_fields

theorem helpers_ready : HelpersReady :=
  ⟨S6.Pilot.letter_normal,
    S6.Pilot.letter_trap,
    S6.Pilot.digit_normal,
    S6.Pilot.digit_trap,
    S6.Pilot.hex_normal,
    S6.Pilot.hex_trap,
    S6.Pilot.space_normal,
    S6.Pilot.space_trap,
    S6.Pilot.word_normal,
    S6.Pilot.word_trap,
    S6.Pilot.at_normal,
    S6.Pilot.at_trap,
    S6.Pilot.punct_normal,
    S6.Pilot.punct_trap,
    S6.Pilot.threshold_digit_normal,
    S6.Pilot.threshold_digit_trap,
    S6.Pilot.declaration_normal,
    S6.Pilot.declaration_trap,
    S6.Pilot.vendor_end_normal,
    S6.Pilot.vendor_end_trap,
    S6.Pilot.trimmed_end_normal,
    S6.Pilot.trimmed_end_trap,
    S6.Pilot.number_overflows_normal,
    S6.Pilot.number_overflows_trap,
    S6.Pilot.ident_end_normal,
    S6.Pilot.ident_end_trap,
    S6.Pilot.emit_normal,
    S6.Pilot.emit_trap,
    S6.Pilot.frame_normal,
    S6.Pilot.frame_trap,
    S6.Pilot.template_end_normal,
    S6.Pilot.template_end_trap,
    S6.Pilot.emit_fields_normal,
    S6.Pilot.emit_fields_trap⟩

#print axioms helpers_ready
end S6.Joint
