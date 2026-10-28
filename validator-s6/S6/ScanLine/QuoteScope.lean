import S6.ScanLine.Read
import S6.ScanLine.LocalEffect
import S6.ScanLine.Syntax

/-!
[inferred] The quote loop retains one actual source scope, including its
permission lists, across plain and escaped bytes.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared quote header, not exit-site histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {frame : Frame} {ir : State}
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

def quotePrivate : List String := ["i","closed","ch","escaped","kind"]

structure QuoteScope (a : EntryInput) (s : Scope) (pos finish : Nat) (closedFlag : Bool := false) : Prop where
  view : SourceView a s
  cursor : machineRead s.context s.loans "i" = .ok (Val.nat .size pos)
  limit : machineRead s.context s.loans "end" = .ok (Val.nat .size finish)
  closed : machineRead s.context s.loans "closed" = .ok (.bool closedFlag)
  writeCursor : (s.readonly.contains "i" || s.loans.contains "i") = false
  writeClosed : (s.readonly.contains "closed" || s.loans.contains "closed") = false
  charAvailable : s.loans.contains "ch" = false
  escapedAvailable : s.loans.contains "escaped" = false
  caller : CallerPermissions s
  locals : Joint.Entry.localsAvailable scanLine s

def quoteStepScope (s : Scope) (pos byte : Nat) : Scope :=
  put (bind s "ch" false (Val.nat .u8 byte)) "i" (Val.nat .size (pos+1))

def quoteEscapedScope (s : Scope) (pos byte escaped : Nat) : Scope :=
  put (bind (quoteStepScope s pos byte) "escaped" false (Val.nat .u8 escaped))
    "i" (Val.nat .size (pos+1+1))

theorem quote_step_effect : LocalEffect quotePrivate s (quoteStepScope s pos byte) :=
  (LocalEffect.bind (by simp [quotePrivate])).trans (LocalEffect.put (by simp [quotePrivate]))

theorem quote_escaped_effect : LocalEffect quotePrivate s (quoteEscapedScope s pos byte escaped) :=
  quote_step_effect.trans ((LocalEffect.bind (by simp [quotePrivate])).trans (LocalEffect.put (by simp [quotePrivate])))

theorem quote_closed_effect : LocalEffect quotePrivate s (put s "closed" (.bool flag)) := LocalEffect.put (by simp [quotePrivate])

theorem cursor_available (header : QuoteScope a s pos finish) : s.loans.contains "i" = false :=
  (Bool.or_eq_false_iff.mp header.writeCursor).2

theorem quote_step_char (header : QuoteScope a s pos finish) (byte : Nat) :
    machineRead (quoteStepScope s pos byte).context (quoteStepScope s pos byte).loans "ch" = .ok (Val.nat .u8 byte) := by
  exact (read_put_other (by decide)).trans (read_bind_scalar header.charAvailable)

theorem quote_step_header (header : QuoteScope a s pos finish) (byte : Nat) :
    QuoteScope a (quoteStepScope s pos byte) (pos+1) finish := by
  refine ⟨(header.view.bind (by decide)).put (by decide),
    read_put_scalar (cursor_available (s := s) header),?_,?_,
    (by simpa only [quoteStepScope,put_readonly,put_loans] using writable_bind_other (name := "ch") (mutable_ := false) (value := Val.nat .u8 byte) header.writeCursor (by decide)),
    (by simpa only [quoteStepScope,put_readonly,put_loans] using writable_bind_other (name := "ch") (mutable_ := false) (value := Val.nat .u8 byte) header.writeClosed (by decide)),header.charAvailable,header.escapedAvailable,
    (header.caller.bind (by decide) (by decide) (by decide)).put,header.locals⟩
  · exact (read_put_other (by decide)).trans ((read_bind_other (by decide)).trans header.limit)
  · exact (read_put_other (by decide)).trans ((read_bind_other (by decide)).trans header.closed)

theorem quote_escaped_header (header : QuoteScope a s pos finish) (byte escaped : Nat) :
    QuoteScope a (quoteEscapedScope s pos byte escaped) (pos+1+1) finish := by
  have middle := quote_step_header header byte
  refine ⟨(middle.view.bind (by decide)).put (by decide),
    read_put_scalar (cursor_available (s := s) header),?_,?_,
    (by simpa only [quoteEscapedScope,put_readonly,put_loans] using writable_bind_other (name := "escaped") (mutable_ := false) (value := Val.nat .u8 escaped) middle.writeCursor (by decide)),
    (by simpa only [quoteEscapedScope,put_readonly,put_loans] using writable_bind_other (name := "escaped") (mutable_ := false) (value := Val.nat .u8 escaped) middle.writeClosed (by decide)),header.charAvailable,header.escapedAvailable,
    (middle.caller.bind (by decide) (by decide) (by decide)).put,header.locals⟩
  · exact (read_put_other (by decide)).trans ((read_bind_other (by decide)).trans middle.limit)
  · exact (read_put_other (by decide)).trans ((read_bind_other (by decide)).trans middle.closed)

theorem quote_closed_header (header : QuoteScope a s pos finish) (flag : Bool) :
    QuoteScope a (put s "closed" (.bool flag)) pos finish flag := by
  refine ⟨header.view.put (by decide),
    (read_put_other (by decide)).trans header.cursor,
    (read_put_other (by decide)).trans header.limit,
    read_put_bool (Bool.or_eq_false_iff.mp header.writeClosed).2,
    header.writeCursor,header.writeClosed,header.charAvailable,header.escapedAvailable,header.caller.put,header.locals⟩

theorem quote_prefix (header : QuoteScope a s pos finish) (inside : pos < finish) (bound : finish ≤ a.n)
    (rest : Prefix fullLayouts fullProgram (quoteBody.drop 2)
      (quoteStepScope s pos (byteAt a s.context.heap.mem pos)) flow final) :
    Prefix fullLayouts fullProgram quoteBody s flow final := by
  rw [quote_body_shape]
  apply Prefix.binding (header.view.index (.var "i") (ExprPath.var header.cursor) (by omega))
  apply add_local_size
    ((read_bind_other (by decide)).trans header.cursor)
    ((by simpa only [quoteStepScope,put_readonly,put_loans] using writable_bind_other (name := "ch") (mutable_ := false) (value := Val.nat .u8 (byteAt a s.context.heap.mem pos)) header.writeCursor (by decide)))
    (by have := header.view.maxInput; change pos+1 ≤ 9007199254740991; omega) (by decide)
  exact rest

theorem quote_step_shared (shared : SharedStateAgree scanLineFn frame ir s.context) :
    SharedStateAgree scanLineFn frame ir (quoteStepScope s pos byte).context :=
  shared_set_local (shared_set_local shared (by decide) (by decide)) (by decide) (by decide)

theorem quote_escaped_shared (shared : SharedStateAgree scanLineFn frame ir s.context) :
    SharedStateAgree scanLineFn frame ir (quoteEscapedScope s pos byte escaped).context :=
  shared_set_local (shared_set_local (quote_step_shared shared) (by decide) (by decide)) (by decide) (by decide)

end S6.ScanLine
