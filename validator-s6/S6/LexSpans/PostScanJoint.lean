import S6.LexSpans.StructuralJoint
import S6.LexSpans.RecoveryJoint

/-!
[inferred] Every actual post-scan refusal value selects its real recovery or
success subtree; no failure code or completion is assumed at the entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired post-scan line tail.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
set_option backward.isDefEq.respectTransparency false

theorem post_scan_source_joint (helpers : Joint.HelpersReady) (scanned : ScannedReady a c l state count depth code bad)
    (source : LineSource a c scope l state count depth code bad) :
    ∃ t final mode, Path a c t ∧ NextLine a l.header.s.base t final mode ∧
      ScanLine.Prefix fullLayouts fullProgram [recoveryStatementSource,advanceSource] scope mode final := by
  by_cases zero : code=0
  · subst code
    obtain ⟨t,final,path,progress,body⟩ := structural_source_joint helpers scanned source
    exact ⟨t,final,.normal,path,progress,body⟩
  · exact refusal_recovery_source_joint scanned source zero

#print axioms post_scan_source_joint
end S6.LexSpans
