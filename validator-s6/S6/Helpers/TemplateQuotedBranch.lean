import S6.Helpers.TemplateDepth

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact template replay retains actual source permissions.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
variable {loans : List String} [ClearLoans loans]
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit scratch slots frames cursor : Nat}
variable {model : Depths} {initial : State} {snapshot : Mem}

theorem template_quote_next_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 34)) (more : cursor < limit) (hl : limit ≤ a.n)
    (done : quoteEnd a snapshot limit (cursor+1) < limit) :
    SourceNext (loans := loans) a initial start limit scratch slots frames (quoteEnd a snapshot limit (cursor+1)+1) model
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  let q := quoteEnd a snapshot limit (cursor+1)
  let advanced := ctx.set "i" (Val.nat .size (cursor+1))
  have ah : TemplateSourceHeader a ir advanced start limit scratch frames (cursor+1) :=
    ((TemplateBindings.of_header h).set_cursor _).header h.memory h.initialized
  obtain ⟨last,loop,lb,heap⟩ := template_quote_loop_source (loans := loans) source ah same (by omega) hl
  have effects : FullFrames a initial scratch slots last.heap model := by
    rw [heap]; exact full
  refine ⟨last.set "i" (Val.nat .size (q+1)),?_,lb.set_cursor _,effects⟩
  apply template_depth_quote_enter (loans := loans) read
  apply TemplateReplay.add_local (loans := loans) (template_read_cursor h) (by change cursor < 2^64; omega) (by decide) (by decide)
    (by change cursor+1 ≤ 9007199254740991; omega)
  apply TemplateReplay.append (loans := loans) loop
  apply TemplateReplay.branch (loans := loans) (b := false)
  · change PureValue (loans := loans) layouts templateProgram last (.binary .ge (.var "i") (.var "limit")) (.bool false)
    exact (pure_nat_ge (loans := loans) (ls := layouts) (p := templateProgram) (lhs := .var "i") (rhs := .var "limit") (PureValue.var (loans := loans) lb.cursor) (PureValue.var (loans := loans) lb.limit) (by change q < 2^64; dsimp [q]; omega) (by change limit < 2^64; omega)).trans
      (by rw [show decide (quoteEnd a snapshot limit (cursor+1) ≥ limit) = false from decide_eq_false (by omega)])
  · exact TemplateReplay.add_local (loans := loans) lb.cursor (by change q < 2^64; dsimp [q]; omega) (by decide) (by decide)
      (by change q+1 ≤ 9007199254740991; dsimp [q]; omega) (TemplateReplay.nil (loans := loans))

theorem template_quote_none_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 34)) (more : cursor < limit) (hl : limit ≤ a.n)
    (done : limit ≤ quoteEnd a snapshot limit (cursor+1)) :
    SourceReturn (loans := loans) a initial scratch slots model
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx none := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have qb := quote_end_bounds a snapshot limit (cursor+1) (by omega)
  let advanced := ctx.set "i" (Val.nat .size (cursor+1))
  have ah : TemplateSourceHeader a ir advanced start limit scratch frames (cursor+1) :=
    ((TemplateBindings.of_header h).set_cursor _).header h.memory h.initialized
  obtain ⟨last,loop,lb,heap⟩ := template_quote_loop_source (loans := loans) source ah same (by omega) hl
  have effects : FullFrames a initial scratch slots last.heap model := by
    rw [heap]; exact full
  refine ⟨last,?_,effects⟩
  apply template_depth_quote_enter (loans := loans) read
  apply TemplateReplay.add_local (loans := loans) (template_read_cursor h) (by change cursor < 2^64; omega) (by decide) (by decide)
    (by change cursor+1 ≤ 9007199254740991; omega)
  apply TemplateReplay.append (loans := loans) loop
  apply TemplateReplay.branch (loans := loans) (b := true)
  · change PureValue (loans := loans) layouts templateProgram last (.binary .ge (.var "i") (.var "limit")) (.bool true)
    exact (pure_nat_ge (loans := loans) (ls := layouts) (p := templateProgram) (lhs := .var "i") (rhs := .var "limit") (PureValue.var (loans := loans) lb.cursor) (PureValue.var (loans := loans) lb.limit) (by change quoteEnd a snapshot limit (cursor+1) < 2^64; omega)
      (by change limit < 2^64; omega)).trans (by rw [show decide (quoteEnd a snapshot limit (cursor+1) ≥ limit) = true from decide_eq_true done])
  · exact TemplateReplay.earlyReturn (loans := loans) (PureValue.noneSize (loans := loans))

end S6.Pilot.ScopeTemplate
