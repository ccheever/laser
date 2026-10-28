import S6.ScanLine.CursorScope
import S6.ScanLine.QuoteLoop

/-!
[inferred] Initialization and the closing tail compose with the shared quoted
loop prefix. All returned refusals bypass the token-classification suffix.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source whole-arm composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {frame : Frame} {ir : State}
variable {a : EntryInput} {s : Scope} {pos finish : Nat} {flag : Bool}

def quoteInitial (s : Scope) (pos : Nat) : Scope :=
  bind (put s "i" (Val.nat .size (pos+1))) "closed" true (.bool false)

theorem quote_initial_effect : LocalEffect quotePrivate s (quoteInitial s pos) :=
  (LocalEffect.put (by simp [quotePrivate])).trans (LocalEffect.bind (by simp [quotePrivate]))

theorem quote_initial_header (header : CursorScope a s pos finish) :
    QuoteScope a (quoteInitial s pos) (pos+1) finish := by
  have cursor := header.put_cursor (pos+1)
  have final : CursorScope a (quoteInitial s pos) (pos+1) finish :=
    cursor.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
  exact ⟨final.view,final.cursor,final.limit,read_bind_bool cursor.closed_available,
    final.writeCursor,writable_bind_mutable cursor.closed_available,final.ch_available,
    final.escaped_available,final.caller,final.locals⟩

theorem quote_initial_source (header : CursorScope a s pos finish) (inside : pos < finish) (bound : finish ≤ a.n) :
    Prefix fullLayouts fullProgram [.addAssign (.local "i") (.num .size 1),.letMut "closed" (.boolean false)]
      s .normal (quoteInitial s pos) := by
  apply add_local_size header.cursor header.writeCursor
    (by have := header.view.maxInput; change pos+1 ≤ 9007199254740991; omega) (by decide)
  exact Prefix.letMut ExprPath.boolean Prefix.nil

def quoteAfterSource : List Surface.Stmt := [
  .branch (.unary .not (.var "closed")) [.earlyReturn (.num .u32 5)] [],
  .set (.local "kind") (.num .u32 3)]

def quoteAfterFlow (flag : Bool) : Surface.Flow :=
  if flag then .normal else .returned (Val.nat .u32 5)
def quoteAfterScope (s : Scope) (flag : Bool) : Scope :=
  if flag then put s "kind" (Val.nat .u32 3) else s

theorem quote_after_effect : LocalEffect quotePrivate s (quoteAfterScope s flag) := by
  cases flag
  · exact LocalEffect.refl
  · exact LocalEffect.put (by simp [quotePrivate])

theorem QuoteScope.cursor_scope (header : QuoteScope a s pos finish flag) : CursorScope a s pos finish :=
  ⟨header.view,header.cursor,header.limit,header.writeCursor,header.caller,header.locals⟩

theorem quote_after_source (header : QuoteScope a s pos finish flag) :
    Prefix fullLayouts fullProgram quoteAfterSource s (quoteAfterFlow flag) (quoteAfterScope s flag) := by
  have test : ExprPath fullLayouts fullProgram (.unary .not (.var "closed")) s (.bool (!flag)) s :=
    ExprPath.unary (expr := .unary .not (.var "closed")) (op := .unary .not)
      (ExprPath.var header.closed) rfl (by intro stack; rfl)
  apply Prefix.branch test
  cases flag
  · exact Prefix.earlyReturn (ExprPath.num (by decide))
  · exact Prefix.setLocal header.caller.kind (ExprPath.num (by decide)) Prefix.nil

theorem quote_after_header (header : QuoteScope a s pos finish flag) :
    CursorScope a (quoteAfterScope s flag) pos finish := by
  cases flag
  · exact header.cursor_scope
  · exact header.cursor_scope.put_aux (by decide) (by decide) (by decide)

theorem quote_after_kind (header : QuoteScope a s pos finish true) :
    machineRead (quoteAfterScope s true).context (quoteAfterScope s true).loans "kind" = .ok (Val.nat .u32 3) :=
  read_put_scalar (Bool.or_eq_false_iff.mp header.caller.kind).2

theorem quote_after_shared (shared : SharedStateAgree scanLineFn frame ir s.context) :
    SharedStateAgree scanLineFn frame ir (quoteAfterScope s flag).context := by
  cases flag
  · exact shared
  · exact shared_set_local shared (by decide) (by decide)

theorem quote_initial_shared (shared : SharedStateAgree scanLineFn frame ir s.context) :
    SharedStateAgree scanLineFn frame ir (quoteInitial s pos).context :=
  shared_set_local (shared_set_local shared (by decide) (by decide)) (by decide) (by decide)

end S6.ScanLine
