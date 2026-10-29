import S6.LexSpans.IRContinuationSteps

/-!
[observed] S3's checked completion excludes every admitted guard and annotation
failure on this entry domain, including inside nested calls. `Within` stops at
the captured function boundary; a continuation's later failure is not admitted.
[inferred] This proves exclusion of the Trap antecedent, with no assumed source
execution. FailureCode covers guards, invariant, rank and decrease failures;
malformed executions and fuel exhaustion are not in that frozen predicate.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete admitted failure coverage at the real function boundary.
-/
namespace S6.LexSpans
open Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot

theorem lex_spans_trap_closed : Joint.Trap lexSpansFn lexSpans LexSpansEntry := by
  intro a c entry ready contract stopped trapped outcome code within halt failure
  obtain ⟨values,t,checked,_,_⟩ := lex_spans_ir ready contract
  exact False.elim (S6.ScanLine.checked_no_within_failure checked within halt failure)

#print axioms lex_spans_trap_closed
end S6.LexSpans
