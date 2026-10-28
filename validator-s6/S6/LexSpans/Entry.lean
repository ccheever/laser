import S6.ScanLine.EntryWrite
import Validator.Showcase.LexerCore.Contracts

/-!
[inferred] Root input correspondence, before executing the five source asserts.
Only the existing S3 storage contract and actual source reads/permissions occur
here. Output and scratch contents, caller stacks, and unrelated loans are free.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — contractual root inputs, without source completion.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot

abbrev lexSpansFn := LaserFragment.fn_935

def refusalBuffer (a : EntryInput) : Buffer :=
  ⟨"refs","refs",.refusals,a.refusals,20,"Refusal",true⟩

def levelBuffer (a : EntryInput) : Buffer :=
  ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩

def savedBuffer (a : EntryInput) : Buffer :=
  ⟨"saved","saved",.saved,savedBase a,5793,"Level",true⟩

/-- The exact S3 descriptor extents satisfy lexer.lsr:194–198. Fresh source
bindings need unloaned names; nested emit/scan calls need the toks region free.
Neither the IR nor source caller continuation is restricted. -/
def LexSpansEntry (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  RootBuffers a c ∧
  Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] ∧
  Joint.Entry.source a entry ∧ Joint.Entry.tokens a entry ∧
  machineRead entry.context entry.loans "refs" = .ok (.buffer (refusalBuffer a)) ∧
  machineRead entry.context entry.loans "levels" = .ok (.buffer (levelBuffer a)) ∧
  machineRead entry.context entry.loans "saved" = .ok (.buffer (savedBuffer a)) ∧
  machineRead entry.context entry.loans "n" = .ok (Val.nat .size a.n) ∧
  machineRead entry.context entry.loans "tok_cap" = .ok (Val.nat .size a.tokenCapacity) ∧
  Joint.Entry.localsAvailable lexSpans entry ∧
  entry.context.reservations.any (fun r => r.1 == "toks") = false ∧
  Joint.Entry.heap c entry

/- Target types (the proofs are supplied in the later milestones):
lex_spans_normal_closed : Joint.Normal lexSpansFn lexSpans LexSpansEntry
lex_spans_trap_closed   : Joint.Trap   lexSpansFn lexSpans LexSpansEntry
-/

end S6.LexSpans
