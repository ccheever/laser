import S6.SurfaceTemplateBindings

-- @ref LLP 0002.003.001#8-the-s6-pilot — one finite source replay for the nested loop, including escaped overshoot.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false
variable {snapshot : Mem}
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit scratch frames cursor : Nat}

def sourceQuoteCondition : Surface.Expr := .binary .andThen
  (.binary .lt (.var "i") (.var "limit")) (.binary .ne (.index "b" (.var "i")) (.num .u8 34))
def sourceQuoteBody : List Surface.Stmt := [.addAssign (.local "i")
  (.conditional (.binary .eq (.index "b" (.var "i")) (.num .u8 92)) (.num .size 2) (.num .size 1))]
def sourceQuoteLoop : Surface.Stmt := .annotatedLoop sourceQuoteCondition [templateCursorInv] templateRank sourceQuoteBody

theorem template_byte_snapshot (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (bound : cursor < a.n+64) :
    Surface.eval layouts p (fuel+2) ctx (.index "b" (.var "i")) = .ok (Val.nat .u8 (byteAt a snapshot cursor)) := by
  rw [template_source_byte source h bound]
  unfold byteAt
  rw [same cursor bound]

theorem template_quote_condition (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Surface.eval layouts templateProgram 4 ctx sourceQuoteCondition =
      .ok (.bool (cursor < limit ∧ byteAt a snapshot cursor ≠ 34)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have width : 2^IntTy.size.width.bits = 18446744073709551616 := rfl
  have test : Surface.eval layouts templateProgram 3 ctx (.binary .lt (.var "i") (.var "limit")) =
      .ok (.bool (cursor < limit)) := eval_nat_lt (template_read_cursor h) (template_read_limit h) (by omega) (by omega)
  rw [show sourceQuoteCondition = .binary .andThen _ _ from rfl,short_circuit_and test]
  by_cases more : cursor < limit
  · have byte : byteAt a snapshot cursor < 256 := (snapshot _).isLt
    have compare := eval_nat_ne (p := templateProgram) (fuel := 2)
      (template_byte_snapshot (fuel := 0) source h same (by omega))
      (eval_num (k := .u8) (n := 34) (by decide)) byte (by decide)
    simp only [show decide (cursor < limit) = true from decide_eq_true more,↓reduceIte,compare,
      Val.asBool,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
    congr 2
    by_cases eq : byteAt a snapshot cursor = 34 <;> simp [more,eq]
  · simp [more,Val.asBool,lift,Except.mapError,Pure.pure,Except.pure]

theorem template_quote_body_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem)
    (more : cursor < limit) (hl : limit ≤ a.n) :
    Exec layouts templateProgram sourceQuoteBody ctx .normal
      (ctx.set "i" (Val.nat .size (cursor+quoteJump a snapshot cursor))) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have width : 2^IntTy.size.width.bits = 18446744073709551616 := rfl
  have byte : byteAt a snapshot cursor < 256 := (snapshot _).isLt
  have test := eval_nat_eq (p := templateProgram) (fuel := 2)
    (template_byte_snapshot (fuel := 0) source h same (by omega))
    (eval_num (k := .u8) (n := 92) (by decide)) byte (by decide)
  have delta : Surface.eval layouts templateProgram 4 ctx
      (.conditional (.binary .eq (.index "b" (.var "i")) (.num .u8 92)) (.num .size 2) (.num .size 1)) =
      .ok (Val.nat .size (quoteJump a snapshot cursor)) := by
    rw [conditional_selected test]
    by_cases escape : byteAt a snapshot cursor = 92 <;>
      simp [escape,quoteJump,eval_num (k := .size) (n := 1) (by decide),eval_num (k := .size) (n := 2) (by decide)]
  apply Exec.addAssign (fuel := 4) (dst := .local "i") (x := Val.nat .size cursor)
    (y := Val.nat .size (quoteJump a snapshot cursor))
    (v := Val.nat .size (cursor+quoteJump a snapshot cursor)) rfl (template_read_cursor h) delta _ rfl Exec.nil
  have jump : 1 ≤ quoteJump a snapshot cursor ∧ quoteJump a snapshot cursor ≤ 2 := by
    unfold quoteJump; split <;> omega
  rw [checked_nat .size cursor (quoteJump a snapshot cursor) (by omega) (by omega)]
  simp only [show cursor+quoteJump a snapshot cursor ≤ IntTy.size.max by change _ ≤ 9007199254740991; omega,↓reduceIte]

theorem template_quote_loop_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    ∃ final, Exec layouts templateProgram [sourceQuoteLoop] ctx .normal final ∧
      TemplateBindings a final start limit scratch frames (quoteEnd a snapshot limit cursor) ∧
      final.heap = ctx.heap := by
  generalize rankEq : limit+1-cursor = rank
  induction rank using Nat.strongRecOn generalizing cursor ctx with
  | ind rank ih =>
    have hn : a.n ≤ 16777214 := source.1.1.1
    have width : 2^IntTy.size.width.bits = 18446744073709551616 := rfl
    have test := template_quote_condition source h same hc hl
    by_cases more : cursor < limit ∧ byteAt a snapshot cursor ≠ 34
    · let next := cursor+quoteJump a snapshot cursor
      have jump : 1 ≤ quoteJump a snapshot cursor ∧ quoteJump a snapshot cursor ≤ 2 := by
        unfold quoteJump; split <;> omega
      have nextHeader : TemplateSourceHeader a ir (ctx.set "i" (Val.nat .size next)) start limit scratch frames next :=
        ((TemplateBindings.of_header h).set_cursor next).header h.memory h.initialized
      obtain ⟨final,loop,bindings,heap⟩ := ih (limit+1-next) (by dsimp [next]; omega) nextHeader (by dsimp [next]; omega) rfl
      refine ⟨final,?_,?_,heap⟩
      · apply Exec.annotatedLoop
        apply Exec.loopTrue (fuel := 4) (by simpa only [show decide (cursor < limit ∧ byteAt a snapshot cursor ≠ 34) = true from decide_eq_true more] using test)
          (template_quote_body_source source h same more.1 hl)
        cases loop with | annotatedLoop run => exact run
      · rw [quoteEnd_more more]
        exact bindings
    · refine ⟨ctx,?_,?_,rfl⟩
      · apply Exec.annotatedLoop
        exact Exec.loopFalse (fuel := 4) (by simpa only [show decide (cursor < limit ∧ byteAt a snapshot cursor ≠ 34) = false from decide_eq_false more] using test) Exec.nil
      · rw [quoteEnd_stop more]
        exact TemplateBindings.of_header h

#print axioms template_quote_loop_source
end S6.Pilot
