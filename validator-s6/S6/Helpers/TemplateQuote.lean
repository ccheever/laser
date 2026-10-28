import S6.Helpers.TemplateEscape

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact template replay retains actual source permissions.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
variable {loans : List String} [ClearLoans loans]
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {snapshot : Mem}
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit scratch frames cursor : Nat}

def sourceQuoteCondition : Surface.Expr := .binary .andThen
  (.binary .lt (.var "i") (.var "limit")) (.binary .ne (.index "b" (.var "i")) (.num .u8 34))
def sourceQuoteBody : List Surface.Stmt := [.addAssign (.local "i")
  (.conditional (.binary .eq (.index "b" (.var "i")) (.num .u8 92)) (.num .size 2) (.num .size 1))]
def sourceQuoteLoop : Surface.Stmt := .annotatedLoop sourceQuoteCondition [templateCursorInv] templateRank sourceQuoteBody

theorem template_quote_condition (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    PureValue (loans := loans) layouts templateProgram ctx sourceQuoteCondition
      (.bool (cursor < limit ∧ byteAt a snapshot cursor ≠ 34)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have test := pure_template_test (loans := loans) source h hc hl
  have byte := pure_nat_ne (loans := loans) (p := templateProgram) (pure_template_byte_snapshot (loans := loans) source h same (by omega))
    (PureValue.num (loans := loans) (n := 34) (by decide)) (snapshot _ |>.isLt) (by decide)
  have combine := pure_andThen (loans := loans) test byte
  apply combine.trans
  by_cases eq : byteAt a snapshot cursor = 34 <;> simp [Bool.decide_and,eq]

theorem template_quote_body_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (more : cursor < limit) (hl : limit ≤ a.n) :
    TemplateReplay (loans := loans) layouts templateProgram sourceQuoteBody ctx .normal
      (ctx.set "i" (Val.nat .size (cursor+quoteJump a snapshot cursor))) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have byte : byteAt a snapshot cursor < 256 := (snapshot _).isLt
  have test := pure_nat_eq (loans := loans) (p := templateProgram) (pure_template_byte_snapshot (loans := loans) source h same (by omega))
    (PureValue.num (loans := loans) (n := 92) (by decide)) byte (by decide)
  have delta : PureValue (loans := loans) layouts templateProgram ctx
      (.conditional (.binary .eq (.index "b" (.var "i")) (.num .u8 92)) (.num .size 2) (.num .size 1))
      (Val.nat .size (quoteJump a snapshot cursor)) := by
    apply pure_conditional (loans := loans) test
    by_cases escape : byteAt a snapshot cursor = 92
    · simpa [escape,quoteJump] using
        (PureValue.num (loans := loans) (layouts := layouts) (p := templateProgram) (c := ctx) (k := .size) (n := 2) (by decide))
    · simpa [escape,quoteJump] using
        (PureValue.num (loans := loans) (layouts := layouts) (p := templateProgram) (c := ctx) (k := .size) (n := 1) (by decide))
  apply TemplateReplay.addAssign (loans := loans) (template_read_cursor h) delta
    (v := Val.nat .size (cursor+quoteJump a snapshot cursor)) _ (TemplateReplay.nil (loans := loans))
  have jump : 1 ≤ quoteJump a snapshot cursor ∧ quoteJump a snapshot cursor ≤ 2 := by
    unfold quoteJump; split <;> omega
  rw [checked_nat .size cursor (quoteJump a snapshot cursor) (by change cursor < 2^64; omega) (by change quoteJump a snapshot cursor < 2^64; omega)]
  simp only [show cursor+quoteJump a snapshot cursor ≤ IntTy.size.max by change _ ≤ 9007199254740991; omega,↓reduceIte]

theorem template_quote_loop_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    ∃ final, TemplateReplay (loans := loans) layouts templateProgram [sourceQuoteLoop] ctx .normal final ∧
      TemplateBindings a final start limit scratch frames (quoteEnd a snapshot limit cursor) ∧ final.heap = ctx.heap := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have all : ∀ (ctx : Surface.Context) cursor,
      TemplateSourceHeader a ir ctx start limit scratch frames cursor → cursor ≤ limit+1 →
      ∃ final, (∀ previous, (decide (((limit+1-cursor : Nat) : Int) < 0) ||
        previous.any (fun old => ((limit+1-cursor : Nat) : Int) >= old)) = false →
        LoopReplay (loans := loans) layouts templateProgram sourceQuoteCondition [templateCursorInv] templateRank sourceQuoteBody []
          previous ctx .normal final) ∧
        TemplateBindings a final start limit scratch frames (quoteEnd a snapshot limit cursor) ∧ final.heap = ctx.heap := by
    intro ctx cursor h hc
    generalize rankEq : limit+1-cursor = rank
    induction rank using Nat.strongRecOn generalizing cursor ctx with
    | ind rank ih =>
      have test := template_quote_condition (loans := loans) source h same hc hl
      by_cases more : cursor < limit ∧ byteAt a snapshot cursor ≠ 34
      · let next := cursor+quoteJump a snapshot cursor
        have jump : 1 ≤ quoteJump a snapshot cursor ∧ quoteJump a snapshot cursor ≤ 2 := by
          unfold quoteJump; split <;> omega
        have nextHeader : TemplateSourceHeader a ir (ctx.set "i" (Val.nat .size next)) start limit scratch frames next :=
          ((TemplateBindings.of_header h).set_cursor next).header h.memory h.initialized
        obtain ⟨final,loop,bindings,heap⟩ := ih (limit+1-next) (by dsimp [next]; omega) (ctx.set "i" (Val.nat .size next)) next nextHeader (by dsimp [next]; omega) rfl
        refine ⟨final,?_,?_,heap⟩
        · intro previous valid
          apply LoopReplay.next (loans := loans) (test.trans (by rw [show decide (cursor < limit ∧ byteAt a snapshot cursor ≠ 34) = true from decide_eq_true more]))
            (pure_template_rank (loans := loans) source h hc hl) (size_asInt _ (by omega)) (by simpa only [rankEq] using valid)
            (template_quote_body_source (loans := loans) source h same more.1 hl) (Or.inl rfl)
            (by
              intro clause member
              have eq : clause = templateCursorInv := by simpa using member
              subst clause
              exact pure_template_cursor_inv (loans := loans) source nextHeader (by dsimp [next]; omega) hl)
          apply loop
          change (decide (((limit+1-next : Nat) : Int) < 0) ||
            decide (((limit+1-next : Nat) : Int) >= ((limit+1-cursor : Nat) : Int))) = false
          simp [show ¬(((limit+1-next : Nat) : Int) < 0) by omega,
            show ¬(((limit+1-next : Nat) : Int) >= ((limit+1-cursor : Nat) : Int)) by dsimp [next]; omega]
        · rw [quoteEnd_more more]
          exact bindings
      · refine ⟨ctx,?_,?_,rfl⟩
        · intro previous valid
          exact LoopReplay.stop (loans := loans) (test.trans (by rw [show decide (cursor < limit ∧ byteAt a snapshot cursor ≠ 34) = false from decide_eq_false more])) (TemplateReplay.nil (loans := loans))
        · rw [quoteEnd_stop more]
          exact TemplateBindings.of_header h
  obtain ⟨final,loop,bindings,heap⟩ := all ctx cursor h hc
  refine ⟨final,?_,bindings,heap⟩
  exact TemplateReplay.annotatedLoop (loans := loans)
    (by
      intro clause member
      have eq : clause = templateCursorInv := by simpa using member
      subst clause
      exact pure_template_cursor_inv (loans := loans) source h hc hl)
    (loop none (by simp))

#print axioms template_quote_loop_source
end S6.Pilot.ScopeTemplate
