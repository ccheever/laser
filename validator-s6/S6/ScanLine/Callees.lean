import S6.JointFields

/-!
[inferred] (orchestrator) The scan lane assumes the twelve immediate callee
joints at their S3 entry predicates, using the actual-scope field-order
contract for emit. This module proves no helper.
-- @ref LLP 0002.003.001#8-the-s6-pilot — the conditional scan/helper lane boundary.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Pilot

/-- A conjunction of normal and trap joints, with arbitrary IR/source callers. -/
structure Callees : Prop where
  at_joint : Joint.Normal LaserFragment.fn_944 atFn Joint.Entry.at ∧
    Joint.Trap LaserFragment.fn_944 atFn Joint.Entry.at
  digit_joint : Joint.Normal LaserFragment.fn_940 digit Joint.Entry.digit ∧
    Joint.Trap LaserFragment.fn_940 digit Joint.Entry.digit
  emit_joint : Joint.Normal LaserFragment.fn_933 emit Joint.Entry.emit_fields ∧
    Joint.Trap LaserFragment.fn_933 emit Joint.Entry.emit_fields
  hex_joint : Joint.Normal LaserFragment.fn_941 hexFn Joint.Entry.hex ∧
    Joint.Trap LaserFragment.fn_941 hexFn Joint.Entry.hex
  ident_end_joint : Joint.Normal LaserFragment.fn_945 identEnd Joint.Entry.ident_end ∧
    Joint.Trap LaserFragment.fn_945 identEnd Joint.Entry.ident_end
  letter_joint : Joint.Normal LaserFragment.fn_939 letter Joint.Entry.letter ∧
    Joint.Trap LaserFragment.fn_939 letter Joint.Entry.letter
  number_overflows_joint : Joint.Normal LaserFragment.fn_938 numberOverflows Joint.Entry.number_overflows ∧
    Joint.Trap LaserFragment.fn_938 numberOverflows Joint.Entry.number_overflows
  punct_joint : Joint.Normal LaserFragment.fn_951 punct Joint.Entry.punct ∧
    Joint.Trap LaserFragment.fn_951 punct Joint.Entry.punct
  space_joint : Joint.Normal LaserFragment.fn_942 spaceFn Joint.Entry.space ∧
    Joint.Trap LaserFragment.fn_942 spaceFn Joint.Entry.space
  template_end_joint : Joint.Normal LaserFragment.fn_947 templateEnd Joint.Entry.template_end ∧
    Joint.Trap LaserFragment.fn_947 templateEnd Joint.Entry.template_end
  vendor_end_joint : Joint.Normal LaserFragment.fn_949 vendorEnd Joint.Entry.vendor_end ∧
    Joint.Trap LaserFragment.fn_949 vendorEnd Joint.Entry.vendor_end
  word_joint : Joint.Normal LaserFragment.fn_943 word Joint.Entry.word ∧
    Joint.Trap LaserFragment.fn_943 word Joint.Entry.word

end S6.ScanLine
