import S6.SurfaceFrameRawExact
import S6.SurfaceReplayLoops
import S6.SurfaceBytePaths
import S6.SurfaceTemplateBindings

-- @ref LLP 0002.003.001#8-the-s6-pilot — template expressions and annotations have permission-polymorphic machine paths.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context}
variable {start limit scratch frames cursor slots committed : Nat} {initial : State} {model : Depths} {snapshot : Mem}

theorem pure_template_byte (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) (bound : cursor < a.n+64) :
    PureValue layouts p ctx (.index "b" (.var "i")) (Val.nat .u8 (byteAt a ir.state.mem cursor)) := by
  intro readonly
  have index := source_index_path (a := a) (p := p) (Scope.mk ctx [] readonly) cursor
    (PureValue.var (template_read_cursor h) readonly) h.source bound (source_nowrap source)
    (by rw [h.initialized]; exact source_initialized source cursor bound)
  simpa only [h.memory] using index

theorem pure_template_byte_snapshot (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (bound : cursor < a.n+64) :
    PureValue layouts p ctx (.index "b" (.var "i")) (Val.nat .u8 (byteAt a snapshot cursor)) :=
  (pure_template_byte source h bound).trans (by unfold byteAt; rw [same cursor bound])

theorem pure_template_top
    (rs : ctx.read "scratch" = .ok (Val.nat .size scratch))
    (rf : ctx.read "frames" = .ok (Val.nat .size frames))
    (positive : 1 ≤ frames) (bound : scratch+frames ≤ IntTy.size.max) :
    PureValue layouts p ctx templateTop (Val.nat .size (scratch+frames-1)) := by
  have top := pure_nat_add (ls := layouts) (p := p) (PureValue.var rs) (PureValue.var rf)
    (by change scratch < 2^64; change scratch+frames ≤ 9007199254740991 at bound; omega)
    (by change frames < 2^64; change scratch+frames ≤ 9007199254740991 at bound; omega) bound
  exact pure_nat_sub top (PureValue.num (by decide))
    (by change scratch+frames < 2^64; change scratch+frames ≤ 9007199254740991 at bound; omega)
    (by decide) (by omega)

theorem pure_template_depth (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (tokens : Tokens a ir) (tail : TemplateTail a committed scratch slots)
    (full : FullFrames a initial scratch slots ir.state model)
    (known : model (frames-1) = some depth) (positive : 1 ≤ frames) (small : frames ≤ slots) :
    PureValue layouts p ctx (.element "toks" templateTop "start") (.scalar .u32 (.bits .w32 depth)) := by
  have hc := tail.2.1
  have cap := tail.2.2
  have he : scratch+(frames-1) = scratch+frames-1 := by omega
  obtain ⟨_,initialized,read⟩ := full.2.1 (frames-1) depth known
  rw [he] at initialized read
  have addr := token_start_surface a ctx (scratch+frames-1) h.tokens (by omega) (token_nowrap tokens)
    ((tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2)
    (by simpa only [h.initialized] using initialized)
  have load : readField layouts ctx "toks" (scratch+frames-1) "start" = .ok (.scalar .u32 (.bits .w32 depth)) := by
    simp only [readField,addr,fieldValue,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rw [token_start_value,h.memory,read]
    rfl
  intro readonly
  exact ExprPath.index (pure_template_top (p := p) (template_read_scratch h) (template_read_frames h) positive
    (by change scratch+frames ≤ 9007199254740991; omega) readonly)
    (nat_value .size _ (by change scratch+frames-1 < 2^64; omega)) load

theorem pure_template_look (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (more : cursor < limit) (hl : limit ≤ a.n) :
    PureValue layouts templateProgram ctx
      (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)])
      (Val.nat .u8 (byteAt a snapshot (cursor+1))) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  intro readonly
  have index : PureValue layouts templateProgram {ctx with reservations := [("b",false)]}
      (.binary .add (.var "i") (.num .size 1)) (Val.nat .size (cursor+1)) :=
    pure_nat_add (PureValue.var (read_reserve_scalar ctx "i" _ (template_read_cursor h)))
      (PureValue.num (by decide)) (by change cursor < 2^64; omega) (by decide)
      (by change cursor+1 ≤ 9007199254740991; omega)
  have call := at_call_path (a := a) (p := templateProgram) ⟨ctx,[],readonly⟩ (cursor+1) (by rfl)
    (PureValue.var (buffer_read h.source) readonly)
    (by simpa only [h.unreserved] using index readonly) h.unreserved (by omega) hn (source_nowrap source)
    (by rw [h.initialized]; exact source_initialized source (cursor+1) (by omega))
  simpa only [byteAt,h.memory,← same (cursor+1) (by omega)] using call

theorem pure_template_dollar (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (more : cursor < limit) (hl : limit ≤ a.n)
    (read : ctx.read "c" = .ok (Val.nat .u8 byte)) (small : byte < 256) :
    PureValue layouts templateProgram ctx
      (.binary .andThen (.binary .eq (.var "c") (.num .u8 36))
        (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 123)))
      (.bool (byte == 36 && byteAt a snapshot (cursor+1) == 123)) :=
  pure_andThen (pure_local_eq read small (by decide) (by decide))
    (pure_nat_eq (pure_template_look source h same more hl) (PureValue.num (by decide)) (snapshot _ |>.isLt) (by decide))

theorem pure_template_test (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    PureValue layouts templateProgram ctx (.binary .lt (.var "i") (.var "limit")) (.bool (cursor < limit)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  exact pure_nat_lt (PureValue.var (template_read_cursor h)) (PureValue.var (template_read_limit h))
    (by change cursor < 2^64; omega) (by change limit < 2^64; omega)

theorem pure_template_limit (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) (hl : limit ≤ a.n) :
    PureValue layouts templateProgram ctx (.binary .add (.var "limit") (.num .size 1)) (Val.nat .size (limit+1)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  exact pure_nat_add (PureValue.var (template_read_limit h)) (PureValue.num (by decide))
    (by change limit < 2^64; omega) (by decide) (by change limit+1 ≤ 9007199254740991; omega)

theorem pure_template_rank (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    PureValue layouts templateProgram ctx templateRank (Val.nat .size (limit+1-cursor)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  exact pure_nat_sub (pure_template_limit source h hl) (PureValue.var (template_read_cursor h))
    (by change limit+1 < 2^64; omega) (by change cursor < 2^64; omega) hc

theorem pure_template_cursor_inv (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    PureValue layouts templateProgram ctx templateCursorInv (.bool true) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have one := pure_template_limit source h hl
  have first := pure_nat_le (PureValue.var (template_read_cursor h)) one
    (by change cursor < 2^64; omega) (by change limit+1 < 2^64; omega)
  have length : PureValue layouts templateProgram ctx (.len "b") (Val.nat .size (a.n+64)) := by
    intro readonly
    exact ExprPath.len (s := Scope.mk ctx [] readonly) (b := "b") (descriptor := sourceBuffer a) (by change ctx.read "b" = .ok (.buffer (sourceBuffer a)); exact buffer_read h.source)
      (by change a.n+64 ≤ 9007199254740991; omega)
  have second := pure_nat_le one length (by change limit+1 < 2^64; omega) (by change a.n+64 < 2^64; omega)
  exact (pure_andThen first second).trans (by simp [hc,show limit+1 ≤ a.n+64 by omega])

theorem pure_template_frames_inv (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (hs : start ≤ limit) (hl : limit ≤ a.n) (positive : 1 ≤ frames) (bound : frames ≤ limit-start) :
    PureValue layouts templateProgram ctx templateFramesInv (.bool true) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have difference : PureValue layouts templateProgram ctx (.binary .sub (.var "limit") (.var "start"))
      (Val.nat .size (limit-start)) :=
    pure_nat_sub (PureValue.var (template_read_limit h)) (PureValue.var (template_read_start h))
      (by change limit < 2^64; omega) (by change start < 2^64; omega) hs
  have first := pure_nat_ge (ls := layouts) (p := templateProgram)
    (PureValue.var (template_read_frames h)) (PureValue.num (n := 1) (by decide))
    (by change frames < 2^64; omega) (by decide)
  have second := pure_nat_le (ls := layouts) (p := templateProgram)
    (PureValue.var (template_read_frames h)) difference
    (by change frames < 2^64; omega) (by change limit-start < 2^64; omega)
  exact (pure_andThen first second).trans (by simp [positive,bound])

theorem pure_template_invariants (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) (hs : start ≤ limit)
    (positive : 1 ≤ frames) (bound : frames ≤ limit-start) :
    PureClauses layouts templateProgram ctx [templateCursorInv,templateFramesInv] := by
  intro clause member
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl
  · exact pure_template_cursor_inv source h hc hl
  · exact pure_template_frames_inv source h hs hl positive bound

end S6.Pilot
