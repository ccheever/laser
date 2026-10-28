import S6.ScanLine.Callees
import Validator.Showcase.LexerCore.Contracts

/-!
[inferred] The existing S3 scan entry plus correspondence and the permissions
needed by actual source calls. These are input facts, not completion premises.
-- @ref LLP 0002.003.001#8-the-s6-pilot — keep the scan theorem at the frozen entry domain.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot

abbrev scanLineFn := LaserFragment.fn_934

/-- `ScanReady` and the exact scalarized S3 inputs, including initial bad_col.
State is observed by named lookup in the caller's actual record order.
Unrelated loans, readonly roots, reservations and both caller stacks are free. -/
def ScanLineEntry (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ (s : LexState) (start finish available : Nat),
    ScanReady a c s start finish available ∧
    Inputs c (s.values "s@1319" ++ [("start@1300", u64 start),
      ("end@1289", u64 finish), ("bad_col@1360", u32 1)]) ∧
    Joint.Entry.source a entry ∧ Joint.Entry.tokens a entry ∧ Joint.FieldEntry.state entry s ∧
    machineRead entry.context entry.loans "start" = .ok (Val.nat .size start) ∧
    machineRead entry.context entry.loans "end" = .ok (Val.nat .size finish) ∧
    machineRead entry.context entry.loans "bad_col" = .ok (Val.nat .u32 1) ∧
    entry.readonly.contains "s" = false ∧ entry.readonly.contains "bad_col" = false ∧
    entry.context.reservations.any (fun r => r.1 == "toks") = false ∧
    Joint.Entry.localsAvailable scanLine entry ∧ Joint.Entry.heap c entry

end S6.ScanLine
