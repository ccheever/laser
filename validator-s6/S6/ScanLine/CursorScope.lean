import S6.ScanLine.Read

/-!
[inferred] The same cursor/read/permission facts serve all selected token arms.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared token-arm entry bookkeeping.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

structure CursorScope (a : EntryInput) (s : Scope) (pos finish : Nat) : Prop where
  view : SourceView a s
  cursor : machineRead s.context s.loans "i" = .ok (Val.nat .size pos)
  limit : machineRead s.context s.loans "end" = .ok (Val.nat .size finish)
  writeCursor : (s.readonly.contains "i" || s.loans.contains "i") = false
  caller : CallerPermissions s
  locals : Joint.Entry.localsAvailable scanLine s

theorem CursorScope.put_cursor (header : CursorScope a s pos finish) (next : Nat) :
    CursorScope a (put s "i" (Val.nat .size next)) next finish := by
  exact ⟨header.view.put (by decide),
    read_put_scalar (Bool.or_eq_false_iff.mp header.writeCursor).2,
    (read_put_other (by decide)).trans header.limit,header.writeCursor,header.caller.put,header.locals⟩

theorem CursorScope.bind_aux (header : CursorScope a s pos finish)
    (buffer : "b" ≠ name) (cursor : "i" ≠ name) (limit : "end" ≠ name)
    (state : "s" ≠ name) (column : "bad_col" ≠ name) (kind : "kind" ≠ name) :
    CursorScope a (bind s name mutable_ value) pos finish := by
  exact ⟨header.view.bind buffer,(read_bind_other cursor).trans header.cursor,
    (read_bind_other limit).trans header.limit,writable_bind_other header.writeCursor cursor,
    header.caller.bind state column kind,header.locals⟩

theorem CursorScope.put_aux (header : CursorScope a s pos finish)
    (buffer : "b" ≠ name) (cursor : "i" ≠ name) (limit : "end" ≠ name) :
    CursorScope a (put s name value) pos finish := by
  exact ⟨header.view.put buffer,(read_put_other cursor).trans header.cursor,
    (read_put_other limit).trans header.limit,header.writeCursor,header.caller.put,header.locals⟩

theorem CursorScope.closed_available (header : CursorScope a s pos finish) : s.loans.contains "closed" = false :=
  header.locals "closed" (by decide)
theorem CursorScope.ch_available (header : CursorScope a s pos finish) : s.loans.contains "ch" = false :=
  header.locals "ch" (by decide)
theorem CursorScope.escaped_available (header : CursorScope a s pos finish) : s.loans.contains "escaped" = false :=
  header.locals "escaped" (by decide)

end S6.ScanLine
