import S6.ScanLine.EmitScope
import S6.ScanLine.LoopScope
import S6.ScanLine.AtInline
import S6.ScanLine.ScalarPredicateCall
import S6.ScanLine.FrontCertificate

/-!
[inferred] The exact source front binds its loaded byte, checks space/comment,
then writes bad_col only on the token path. Calls consume the supplied joints.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source front at actual permissions.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def frontSource : List Surface.Stmt := loopBody.take 5
def byteScope (s : Scope) (byte : BitVec 8) : Scope := bind s "c" false (Val.nat .u8 byte.toNat)
def tokenFront (s : Scope) (cursor base : Nat) : Scope :=
  put (bind s "begin" false (Val.nat .size cursor)) "bad_col" (Val.nat .u32 (cursor-base+1))
def commentExpr : Surface.Expr := .binary .andThen (.binary .eq (.var "c") (.num .u8 47))
  (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 47))

theorem front_source_shape : frontSource = [
    .binding false "c" none (.index "b" (.var "i")),
    .branch (.call "space" [.var "c"]) whitespace [],
    .branch commentExpr [.breakLoop] [],
    .binding false "begin" none (.var "i"),
    .set (.local "bad_col") (.unwrap (.tryU32 emitColumnExpr))] := rfl

theorem unsigned_conversion {layouts : List Layout} {p : Surface.Program} {expr : Surface.Expr} {s : Scope} {n : Nat}
    (value : ExprPath layouts p expr s (Val.nat .size n) s)
    (small : n < 2^64) (bound : n ≤ 4294967295) :
    ExprPath layouts p (.unwrap (.tryU32 expr)) s (Val.nat .u32 n) s := by
  have convert : applyUnary .tryU32 (Val.nat .size n) = .ok (.option32 (some (BitVec.ofNat 32 n))) := by
    simp [applyUnary,Val.asInt,Val.nat,Value.asInt,integer,IntTy.signed,IntTy.width,Width.bits,
      Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt small,
      show (Signedness.unsigned == .signed) = false from rfl,show (n : Int) ≤ 4294967295 by omega,IntTy.max]
  exact ExprPath.unary (expr := .unwrap (.tryU32 expr)) (op := .unwrap)
    (ExprPath.unary (expr := .tryU32 expr) (op := .tryU32) value convert (by intro stack; rfl)) rfl (by intro stack; rfl)

theorem source_column (fields : FieldsAgree s.context state) (free : s.loans.contains "s" = false)
    (firstRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size cursor))
    (ordered : state.base ≤ cursor) (bound : cursor+1 ≤ IntTy.size.max) :
    ExprPath fullLayouts fullProgram emitColumnExpr s (Val.nat .size (cursor-state.base+1)) s := by
  have base := ExprPath.field (layouts := fullLayouts) (p := fullProgram)
    (field_machine_read free (fields "base" (Val.nat .size state.base) (by simp [stateFields])))
  exact size_add (size_sub (ExprPath.var firstRead) base
    (by change cursor+1 ≤ 9007199254740991 at bound; change cursor ≤ 9007199254740991; omega) ordered)
    (ExprPath.num (k := .size) (n := 1) (by decide))
    (by change cursor+1 ≤ 9007199254740991 at bound; change cursor-state.base+1 ≤ 9007199254740991; omega)

theorem comment_test (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (cursor finish : Nat)
    (live : LiveFrame scanLineFn c) (src : Source a c) (header : LoopScope a s cursor finish)
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 (byteAt a c.state.mem cursor)))
    (heap : Joint.Entry.heap c s) (inside : cursor < finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram commentExpr s (.bool (commentFlag a c.state.mem cursor)) s := by
  have hn := header.view.maxInput
  have byteSmall : byteAt a c.state.mem cursor < 256 := BitVec.isLt _
  have left := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var byteRead)
    (ExprPath.num (k := .u8) (n := 47) (by decide)) byteSmall (by decide)
  have arg : ExprPath fullLayouts fullProgram (.binary .add (.var "i") (.num .size 1)) (readBorrow s "b")
      (Val.nat .size (cursor+1)) (readBorrow s "b") := size_add (layouts := fullLayouts) (p := fullProgram) (ExprPath.var (read_borrow_scalar header.cursor))
    (ExprPath.num (k := .size) (n := 1) (by decide)) (by change cursor+1 ≤ 9007199254740991; omega)
  have look := at_inline_call callees a c s (cursor+1) live src heap header.view.read (by omega) arg
  have within : cursor+1 < a.n+64 := by omega
  have look : ExprPath fullLayouts fullProgram (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) s
      (Val.nat .u8 (byteAt a c.state.mem (cursor+1))) s := by simpa only [within,ite_true,←heap.1] using look
  exact ExprPath.andThen left (nat_eq look (ExprPath.num (k := .u8) (n := 47) (by decide)) (BitVec.isLt _) (by decide))

theorem front_source (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (state : LexState)
    (cursor finish : Nat) (live : LiveFrame scanLineFn c) (src : Source a c)
    (header : LoopScope a s cursor finish) (fields : FieldsAgree s.context state)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : cursor < finish) (bound : finish ≤ a.n) (baseBound : state.base ≤ cursor)
    (nonspace : spaceByte (byteAt a c.state.mem cursor) = false) :
    Prefix fullLayouts fullProgram frontSource s
      (if commentFlag a c.state.mem cursor then .breakLoop else .normal)
      (if commentFlag a c.state.mem cursor then byteScope s (c.state.mem (a.source+BitVec.ofNat 64 cursor))
        else tokenFront (byteScope s (c.state.mem (a.source+BitVec.ofNat 64 cursor))) cursor state.base) := by
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  let loaded := byteScope s byte
  have hn := header.view.maxInput
  have loadPath : ExprPath fullLayouts fullProgram (.index "b" (.var "i")) s (Val.nat .u8 byte.toNat) s := by
    simpa only [byte,shared.1,byteAt] using header.view.index (.var "i") (ExprPath.var header.cursor) (by omega)
  have loadedHeader : LoopScope a loaded cursor finish := header.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide)
  have loadedRead : machineRead loaded.context loaded.loans "c" = .ok (Val.nat .u8 byte.toNat) :=
    read_bind_scalar (header.locals "c" (by decide))
  have loadedShared : SharedStateAgree scanLineFn c.frame c.state loaded.context := shared_set_local shared (by decide) (by decide)
  have testSpace := scalar_predicate_call callees a .space byte loaded (ExprPath.var loadedRead)
  have testComment := comment_test callees a c loaded cursor finish live src loadedHeader loadedRead
    ⟨loadedShared.1,loadedShared.2.1⟩ inside bound
  rw [front_source_shape]
  apply Prefix.binding loadPath
  apply Prefix.branch testSpace
  simp only [ScalarPredicate.meaning,show spaceByte byte.toNat=false from nonspace,Bool.false_eq_true,ite_false,List.nil_append]
  apply Prefix.branch testComment
  by_cases comment : commentFlag a c.state.mem cursor = true
  · simp only [comment,ite_true,List.cons_append,List.nil_append]
    exact Prefix.breakLoop
  · have notComment : commentFlag a c.state.mem cursor = false := Bool.eq_false_iff.mpr comment
    simp only [notComment,Bool.false_eq_true,ite_false,List.nil_append]
    have loadedEffect : LocalEffect ["c"] s loaded := LocalEffect.bind (by simp)
    have loadedFields := fields_local fields loadedEffect (by simp)
    let begun := bind loaded "begin" false (Val.nat .size cursor)
    have beginHeader : LoopScope a begun cursor finish := loadedHeader.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide)
    have beginFields : FieldsAgree begun.context state := fields_local loadedFields (LocalEffect.bind (by simp : "begin" ∈ ["begin"])) (by simp)
    have firstRead : machineRead begun.context begun.loans "begin" = .ok (Val.nat .size cursor) :=
      read_bind_scalar (header.locals "begin" (by decide))
    apply Prefix.binding (ExprPath.var loadedHeader.cursor)
    apply Prefix.setLocal beginHeader.column
      (unsigned_conversion (source_column beginFields (Bool.or_eq_false_iff.mp beginHeader.state).2 firstRead baseBound
        (by change cursor+1 ≤ 9007199254740991; omega)) (by omega) (by omega))
    exact Prefix.nil

#print axioms front_source
end S6.ScanLine
