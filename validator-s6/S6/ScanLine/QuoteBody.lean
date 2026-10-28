import S6.ScanLine.QuoteScope

/-!
[inferred] Finite construct certificates for quoted-loop arms. All escapes
share one certificate and all arms share the same scope/effect relation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source branch certificates without branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

def invalidByte (byte : Nat) : Bool :=
  byte != 110 && byte != 116 && byte != 34 && byte != 92 && byte != 96 && byte != 36

theorem invalid_escape_test
    (read : machineRead s.context s.loans "escaped" = .ok (Val.nat .u8 byte)) (small : byte < 256) :
    ExprPath fullLayouts fullProgram invalidEscape s (.bool (invalidByte byte)) s := by
  have a := local_ne_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 110 ≤ IntTy.u8.max) (by decide : 110 < 2^IntTy.u8.width.bits)
  have b := local_ne_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 116 ≤ IntTy.u8.max) (by decide : 116 < 2^IntTy.u8.width.bits)
  have c := local_ne_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 34 ≤ IntTy.u8.max) (by decide : 34 < 2^IntTy.u8.width.bits)
  have d := local_ne_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 92 ≤ IntTy.u8.max) (by decide : 92 < 2^IntTy.u8.width.bits)
  have e := local_ne_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 96 ≤ IntTy.u8.max) (by decide : 96 < 2^IntTy.u8.width.bits)
  have f := local_ne_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 36 ≤ IntTy.u8.max) (by decide : 36 < 2^IntTy.u8.width.bits)
  exact ExprPath.andThen (ExprPath.andThen (ExprPath.andThen (ExprPath.andThen (ExprPath.andThen a b) c) d) e) f

theorem quote_plain_source (header : QuoteScope a s pos finish)
    (inside : pos < finish) (bound : finish ≤ a.n)
    (notClose : byteAt a s.context.heap.mem pos ≠ 34)
    (notSlash : byteAt a s.context.heap.mem pos ≠ 92) :
    Prefix fullLayouts fullProgram quoteBody s .normal
      (quoteStepScope s pos (byteAt a s.context.heap.mem pos)) := by
  apply quote_prefix header inside bound
  change Prefix fullLayouts fullProgram [.branch _ _ _,.branch _ _ _] _ _ _
  have read := quote_step_char header (byteAt a s.context.heap.mem pos)
  have small : byteAt a s.context.heap.mem pos < 256 := (s.context.heap.mem _).isLt
  apply Prefix.branch (b := false)
    (by simpa only [beq_eq_false_iff_ne.mpr notClose] using local_eq_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 34 ≤ IntTy.u8.max) (by decide : 34 < 2^IntTy.u8.width.bits))
  apply Prefix.branch (b := false)
    (by simpa only [beq_eq_false_iff_ne.mpr notSlash] using local_eq_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 92 ≤ IntTy.u8.max) (by decide : 92 < 2^IntTy.u8.width.bits))
  exact Prefix.nil

theorem quote_close_source (header : QuoteScope a s pos finish)
    (inside : pos < finish) (bound : finish ≤ a.n)
    (close : byteAt a s.context.heap.mem pos = 34) :
    Prefix fullLayouts fullProgram quoteBody s .breakLoop
      (put (quoteStepScope s pos (byteAt a s.context.heap.mem pos)) "closed" (.bool true)) := by
  apply quote_prefix header inside bound
  change Prefix fullLayouts fullProgram [.branch _ _ _,.branch _ _ _] _ _ _
  have read := quote_step_char header (byteAt a s.context.heap.mem pos)
  have small : byteAt a s.context.heap.mem pos < 256 := (s.context.heap.mem _).isLt
  apply Prefix.branch (b := true)
    (by exact expr_result (local_eq_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 34 ≤ IntTy.u8.max) (by decide : 34 < 2^IntTy.u8.width.bits)) (by simp [close]))
  exact Prefix.setLocal (quote_step_header header _).writeClosed ExprPath.boolean Prefix.breakLoop

theorem quote_slash_source (header : QuoteScope a s pos finish)
    (inside : pos < finish) (bound : finish ≤ a.n)
    (slash : byteAt a s.context.heap.mem pos = 92)
    (rest : Prefix fullLayouts fullProgram quoteEscape
      (quoteStepScope s pos (byteAt a s.context.heap.mem pos)) flow final) :
    Prefix fullLayouts fullProgram quoteBody s flow final := by
  apply quote_prefix header inside bound
  change Prefix fullLayouts fullProgram [.branch _ _ _,.branch _ _ _] _ _ _
  have read := quote_step_char header (byteAt a s.context.heap.mem pos)
  have small : byteAt a s.context.heap.mem pos < 256 := (s.context.heap.mem _).isLt
  apply Prefix.branch (b := false)
    (by exact expr_result (local_eq_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 34 ≤ IntTy.u8.max) (by decide : 34 < 2^IntTy.u8.width.bits)) (by simp [slash]))
  apply Prefix.branch (b := true)
    (by exact expr_result (local_eq_num (layouts := fullLayouts) (p := fullProgram) read small (by decide : 92 ≤ IntTy.u8.max) (by decide : 92 < 2^IntTy.u8.width.bits)) (by simp [slash]))
  exact rest

theorem quote_at_end_source (header : QuoteScope a s pos finish)
    (inside : pos < finish) (bound : finish ≤ a.n)
    (slash : byteAt a s.context.heap.mem pos = 92) (atEnd : pos+1 = finish) :
    Prefix fullLayouts fullProgram quoteBody s (.returned (Val.nat .u32 4))
      (quoteStepScope s pos (byteAt a s.context.heap.mem pos)) := by
  apply quote_slash_source header inside bound slash
  rw [quote_escape_shape]
  have middle := quote_step_header header (byteAt a s.context.heap.mem pos)
  apply Prefix.branch (b := true)
    (by simpa only [atEnd,beq_self_eq_true] using (nat_eq (layouts := fullLayouts) (p := fullProgram)
      (ExprPath.var middle.cursor) (ExprPath.var middle.limit)
      (by have := header.view.maxInput; change pos+1 < 2^64; omega)
      (by have := header.view.maxInput; change finish < 2^64; omega)))
  exact Prefix.earlyReturn (ExprPath.num (by decide))

theorem quote_escaped_source (header : QuoteScope a s pos finish)
    (inside : pos < finish) (bound : finish ≤ a.n)
    (slash : byteAt a s.context.heap.mem pos = 92) (more : pos+1 < finish) :
    Prefix fullLayouts fullProgram quoteBody s
      (if invalidByte (byteAt a s.context.heap.mem (pos+1)) then .returned (Val.nat .u32 4) else .normal)
      (quoteEscapedScope s pos (byteAt a s.context.heap.mem pos) (byteAt a s.context.heap.mem (pos+1))) := by
  apply quote_slash_source header inside bound slash
  rw [quote_escape_shape]
  have middle := quote_step_header header (byteAt a s.context.heap.mem pos)
  apply Prefix.branch (b := false)
    (by simpa only [beq_eq_false_iff_ne.mpr (show pos+1 ≠ finish by omega)] using (nat_eq (layouts := fullLayouts) (p := fullProgram)
      (ExprPath.var middle.cursor) (ExprPath.var middle.limit)
      (by have := header.view.maxInput; change pos+1 < 2^64; omega)
      (by have := header.view.maxInput; change finish < 2^64; omega)))
  apply Prefix.binding (middle.view.index (.var "i") (ExprPath.var middle.cursor) (by omega))
  apply add_local_size
    ((read_bind_other (by decide)).trans middle.cursor)
    (writable_bind_other (name := "escaped") middle.writeCursor (by decide))
    (by have := header.view.maxInput; change pos+1+1 ≤ 9007199254740991; omega) (by decide)
  have read : machineRead
      (quoteEscapedScope s pos (byteAt a s.context.heap.mem pos) (byteAt a s.context.heap.mem (pos+1))).context
      (quoteEscapedScope s pos (byteAt a s.context.heap.mem pos) (byteAt a s.context.heap.mem (pos+1))).loans "escaped" =
      .ok (Val.nat .u8 (byteAt a s.context.heap.mem (pos+1))) :=
    (read_put_other (by decide)).trans (read_bind_scalar header.escapedAvailable)
  apply Prefix.branch (invalid_escape_test read (s.context.heap.mem _ |>.isLt))
  cases test : invalidByte (byteAt a s.context.heap.mem (pos+1))
  · exact Prefix.nil
  · exact Prefix.earlyReturn (ExprPath.num (by decide))

#print axioms quote_plain_source
#print axioms quote_close_source
#print axioms quote_at_end_source
#print axioms quote_escaped_source
end S6.ScanLine
