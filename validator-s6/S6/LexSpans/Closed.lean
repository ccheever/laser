import S6.LexSpans.Normal
import S6.LexSpans.Trap

/-!
[observed] Every helper and scan_line is closed with standard axioms.
[inferred] Instantiation closes the root normal theorem; the root trap theorem
covers exactly the frozen finite guard/invariant/rank/decrease failure interface.
-- @ref LLP 0002.003.001#8-the-s6-pilot — unconditional complete lex_spans joints.
-/
namespace S6.LexSpans

theorem lex_spans_normal_closed : Joint.Normal lexSpansFn S6.Pilot.lexSpans LexSpansEntry :=
  lex_spans_normal Joint.helpers_ready S6.ScanLine.scan_line_normal_closed

#print axioms lex_spans_normal_closed
#print axioms lex_spans_trap_closed
end S6.LexSpans
