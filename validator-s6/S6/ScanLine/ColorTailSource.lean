import S6.ScanLine.ColorPostExact
import S6.ScanLine.AtInline
import S6.ScanLine.Arithmetic

/-!
[inferred] Actual source count binding, predicate calls, refusal 7 and kind 5
compose by generic expression and statement rules. No source history is used.
-- @ref LLP 0002.003.001#8-the-s6-pilot — color acceptance source composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def colorCountExpr : Surface.Expr := .binary .sub (.binary .sub (.var "i") (.var "begin")) (.num .size 1)
def colorCountAllowed : Surface.Expr := .group (.binary .orElse
  (.binary .orElse (.binary .orElse (.binary .eq (.var "count") (.num .size 3))
    (.binary .eq (.var "count") (.num .size 4))) (.binary .eq (.var "count") (.num .size 6)))
  (.binary .eq (.var "count") (.num .size 8)))
def colorAtExpr : Surface.Expr := .call "at" [.var "b",.var "i"]
def colorAcceptExpr : Surface.Expr := .group (.binary .andThen
  (.binary .andThen colorCountAllowed (.unary .not (.call "word" [colorAtExpr])))
  (.binary .ne colorAtExpr (.num .u8 45)))
def colorTailSource : List Surface.Stmt := color.drop 2
def colorCountScope (s : Scope) (count : Nat) : Scope := bind s "count" false (Val.nat .size count)
def colorTailScope (s : Scope) (accept : Bool) : Scope := if accept then put s "kind" (Val.nat .u32 5) else s
def colorSourceFlow (accept : Bool) : Surface.Flow := if accept then .normal else .returned (Val.nat .u32 7)

theorem color_source_shape : color = [.addAssign (.local "i") (.num .size 1),hexLoop] ++ colorTailSource := rfl
theorem color_tail_source_shape : colorTailSource = [
    .binding false "count" none colorCountExpr,
    .branch (.unary .not colorAcceptExpr) [.earlyReturn (.num .u32 7)] [],
    .set (.local "kind") (.num .u32 5)] := rfl

theorem color_count_allowed (s : Scope) (count : Nat) (small : count < 2^64)
    (read : machineRead s.context s.loans "count" = .ok (Val.nat .size count)) :
    ExprPath fullLayouts fullProgram colorCountAllowed s
      (.bool ((count == 3 || count == 4) || count == 6 || count == 8)) s := by
  have eq3 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .size) (n := 3) (by decide)) small (by decide)
  have eq4 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .size) (n := 4) (by decide)) small (by decide)
  have eq6 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .size) (n := 6) (by decide)) small (by decide)
  have eq8 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .size) (n := 8) (by decide)) small (by decide)
  exact ExprPath.group (ExprPath.orElse (ExprPath.orElse (ExprPath.orElse eq3 eq4) eq6) eq8)

theorem color_accept_source (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (count next finish : Nat)
    (live : LiveFrame scanLineFn c) (src : Source a c) (heap : Joint.Entry.heap c s)
    (header : CursorScope a s next finish) (bound : finish ≤ a.n) (upper : next ≤ finish) (countSmall : count < 2^64)
    (countRead : machineRead s.context s.loans "count" = .ok (Val.nat .size count)) :
    ExprPath fullLayouts fullProgram colorAcceptExpr s
      (.bool (colorAccepted count (byteAt a s.context.heap.mem next))) s := by
  have hn := header.view.maxInput
  have look := at_inline_call callees a c s next live src heap header.view.read (by omega)
    (ExprPath.var (read_borrow_scalar header.cursor))
  have atValue : ExprPath fullLayouts fullProgram colorAtExpr s
      (Val.nat .u8 (byteAt a s.context.heap.mem next)) s := by
    simpa only [colorAtExpr,show next < a.n+64 by omega,ite_true] using look
  have wordValue := scalar_predicate_call callees a .word (s.context.heap.mem (a.source+BitVec.ofNat 64 next)) s atValue
  have notWord : ExprPath fullLayouts fullProgram (.unary .not (.call "word" [colorAtExpr])) s
      (.bool (!wordByte (byteAt a s.context.heap.mem next))) s :=
    ExprPath.unary (expr := .unary .not (.call "word" [colorAtExpr])) (op := .unary .not) wordValue rfl (by intro stack; rfl)
  have notDash : ExprPath fullLayouts fullProgram (.binary .ne colorAtExpr (.num .u8 45)) s
      (.bool (byteAt a s.context.heap.mem next != 45)) s := by
    apply ExprPath.nat_binary atValue (ExprPath.num (by decide)) rfl rfl (BitVec.isLt _) (by decide)
    rfl
  exact ExprPath.group (ExprPath.andThen (ExprPath.andThen (color_count_allowed s count countSmall countRead) notWord) notDash)

theorem color_tail_source (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (begin next finish : Nat)
    (live : LiveFrame scanLineFn c) (src : Source a c) (heap : Joint.Entry.heap c s)
    (header : CursorScope a s next finish) (inside : begin < next) (upper : next ≤ finish) (bound : finish ≤ a.n)
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size begin)) :
    Prefix fullLayouts fullProgram colorTailSource s
      (colorSourceFlow (colorAccepted (next-begin-1) (byteAt a s.context.heap.mem next)))
      (colorTailScope (colorCountScope s (next-begin-1))
        (colorAccepted (next-begin-1) (byteAt a s.context.heap.mem next))) := by
  have hn := header.view.maxInput
  have countValue : ExprPath fullLayouts fullProgram colorCountExpr s (Val.nat .size (next-begin-1)) s :=
    size_sub (size_sub (ExprPath.var header.cursor) (ExprPath.var beginRead) (by change next ≤ 9007199254740991; omega) (by omega))
      (ExprPath.num (by decide)) (by change next-begin ≤ 9007199254740991; omega) (by omega)
  let after_ := colorCountScope s (next-begin-1)
  have afterHeader : CursorScope a after_ next finish :=
    header.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
  have testValue := color_accept_source callees a c after_ (next-begin-1) next finish live src heap afterHeader bound upper
    (by omega) (read_bind_scalar (header.locals "count" (by decide)))
  have negative : ExprPath fullLayouts fullProgram (.unary .not colorAcceptExpr) after_
      (.bool (!(colorAccepted (next-begin-1) (byteAt a s.context.heap.mem next)))) after_ :=
    ExprPath.unary (expr := .unary .not colorAcceptExpr) (op := .unary .not) testValue rfl (by intro stack; rfl)
  rw [color_tail_source_shape]
  apply Prefix.binding countValue
  apply Prefix.branch negative
  cases accepted : colorAccepted (next-begin-1) (byteAt a s.context.heap.mem next)
  · exact Prefix.earlyReturn (ExprPath.num (by decide))
  · exact Prefix.setLocal afterHeader.caller.kind (ExprPath.num (by decide)) Prefix.nil

theorem color_tail_effect (s : Scope) (count : Nat) (accept : Bool) :
    LocalEffect ["count","kind"] s (colorTailScope (colorCountScope s count) accept) := by
  cases accept
  · exact LocalEffect.bind (by simp)
  · exact (LocalEffect.bind (by simp)).trans (LocalEffect.put (by simp))

#print axioms color_tail_source
end S6.ScanLine
