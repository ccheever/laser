import S6.SurfaceTemplateBody

-- @ref LLP 0002.003.001#8-the-s6-pilot — branch certificates use the same call, assignment, exit and full-effect rules.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit scratch slots frames cursor : Nat}
variable {model : Depths} {initial : State} {snapshot : Mem}

def sourceFrameContext (ctx : Surface.Context) (a : EntryInput) (index : Nat) (depth : BitVec 32) : Surface.Context :=
  {ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)}
def sourceDepthContext (ctx : Surface.Context) (a : EntryInput) (index : Nat) (depth : BitVec 32) : Surface.Context :=
  {ctx with heap := sourceHeap ctx.heap (storedState ctx.heap (tokenBuffer a) (tokenField "start" 0)
    (tokenAddress a index 0) (.bits .w32 depth) default)}

theorem template_frame_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (d : Nat) (hd : d < 2^32) (cap : scratch+frames < a.tokenCapacity) (cap53 : a.tokenCapacity < 2^53)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (rest : Exec layouts templateProgram ss (sourceFrameContext ctx a (scratch+frames) (BitVec.ofNat 32 d)) flow final) :
    Exec layouts templateProgram (templateFrame d :: ss) ctx flow final := by
  apply frame_invoke_source (fuel := 1) (index := scratch+frames) (depth := BitVec.ofNat 32 d)
  · exact eval_nat_add (fuel := 1)
      (read_reserve_scalar ctx "scratch" _ h.scratch) (read_reserve_scalar ctx "frames" _ h.frames)
      (by change scratch < 2^64; omega) (by change frames < 2^64; omega)
      (by change scratch+frames ≤ 9007199254740991; omega)
  · exact eval_num (by change d ≤ 4294967295; omega)
  · exact buffer_read h.tokens
  · exact h.unreserved
  · exact cap
  · exact nowrap
  · exact align
  · exact rest

theorem template_look_eval (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (more : cursor < limit) (hl : limit ≤ a.n) :
    Surface.eval layouts templateProgram 10 ctx
      (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) =
      .ok (Val.nat .u8 (byteAt a snapshot (cursor+1))) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have index : Surface.eval layouts templateProgram 9 ctx (.binary .add (.var "i") (.num .size 1)) =
      .ok (Val.nat .size (cursor+1)) :=
    eval_nat_add (template_read_cursor h) (eval_num (by decide)) (by change cursor < 2^64; omega) (by decide)
      (by change cursor+1 ≤ 9007199254740991; omega)
  have call := at_call_eval_for a ctx (.var "b") (.binary .add (.var "i") (.num .size 1)) (cursor+1) 1
    (by omega) hn (buffer_read h.source) index (source_nowrap source)
    (by intro i hi; rw [h.initialized]; exact source_initialized source i hi) h.unreserved (by rfl)
  simpa only [show cursor+1 < a.n+64 by omega,↓reduceIte,byteAt,h.memory,← same (cursor+1) (by omega)] using call

theorem template_dollar_test (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (more : cursor < limit) (hl : limit ≤ a.n)
    (read : ctx.read "c" = .ok (Val.nat .u8 byte)) (small : byte < 256) :
    Surface.eval layouts templateProgram 12 ctx
      (.binary .andThen (.binary .eq (.var "c") (.num .u8 36))
        (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 123))) =
      .ok (.bool (byte == 36 && byteAt a snapshot (cursor+1) == 123)) := by
  have left := eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 9) read small (by decide : 36 < 256) (by decide)
  have right := eval_nat_eq (fuel := 10) (p := templateProgram) (template_look_eval source h same more hl)
    (eval_num (k := .u8) (n := 123) (by decide)) (snapshot _ |>.isLt) (by decide)
  rw [short_circuit_and left]
  cases eq : byte == 36 <;> simp only [eq,↓reduceIte,right,Val.asBool,lift,Except.mapError,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_and,Bool.true_and,Bool.false_eq_true]

theorem template_zero_plain_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 byte)) (small : byte < 256) (tick : byte ≠ 96)
    (dollar : Surface.eval layouts templateProgram 12 ctx
      (.binary .andThen (.binary .eq (.var "c") (.num .u8 36))
        (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 123))) = .ok (.bool false))
    (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext a initial start limit scratch slots frames (cursor+1) model
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  refine ⟨ctx.set "i" (Val.nat .size (cursor+1)),?_,h.set_cursor _,full⟩
  apply Exec.elseIf
  apply Exec.branch (fuel := 2) (b := false)
    (eval_local_eq_false (fuel := 0) read small (by decide : 96 < 256) (by decide) tick)
  apply Exec.branch dollar
  exact exec_add_local h.cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound Exec.nil

theorem template_zero_pop_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 96)) (many : 1 < frames) (fs : frames < 2^53)
    (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext a initial start limit scratch slots (frames-1) (cursor+1) model
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  refine ⟨(ctx.set "frames" (Val.nat .size (frames-1))).set "i" (Val.nat .size (cursor+1)),?_,
    (h.set_frames _).set_cursor _,full⟩
  apply Exec.elseIf
  apply Exec.branch (fuel := 2) (b := true) (eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 0) read (by decide) (by decide) (by decide))
  apply exec_sub_local h.frames (by change frames < 2^64; omega) (by decide) (by decide) (by omega)
  apply Exec.branch (fuel := 2) (b := false)
    (eval_local_eq_false (fuel := 0)
      (read_set_scalar ctx "frames" .size _) (by change frames-1 < 2^64; omega) (by decide : 0 < 2^64) (by decide) (by omega))
  exact exec_add_local (h.set_frames _).cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound Exec.nil

theorem template_zero_close_source (h : TemplateBindings a ctx start limit scratch 1 cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 96)) (bound : cursor+1 ≤ 9007199254740991) :
    SourceReturn a initial scratch slots model
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx (some (BitVec.ofNat 64 (cursor+1))) := by
  refine ⟨ctx.set "frames" (Val.nat .size 0),?_,full⟩
  apply Exec.elseIf
  apply Exec.branch (fuel := 2) (b := true) (eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 0) read (by decide) (by decide) (by decide))
  apply exec_sub_local h.frames (by decide) (by decide) (by decide) (by decide)
  apply Exec.branch (fuel := 2) (b := true)
    (eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 0) (read_set_scalar ctx "frames" .size _) (by decide) (by decide) (by decide))
  apply Exec.earlyReturn (fuel := 3)
  exact some_size (eval_nat_add (h.set_frames 0).cursor (eval_num (by decide))
    (by change cursor < 2^64; omega) (by decide) bound)

theorem template_zero_push_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 36))
    (dollar : Surface.eval layouts templateProgram 12 ctx
      (.binary .andThen (.binary .eq (.var "c") (.num .u8 36))
        (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 123))) = .ok (.bool true))
    (hj : frames < slots) (cap : scratch+slots ≤ a.tokenCapacity) (cap53 : a.tokenCapacity < 2^53)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (bound : cursor+2 ≤ 9007199254740991) :
    SourceNext a initial start limit scratch slots (frames+1) (cursor+2) (setDepth model frames 1)
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  let pushed := sourceFrameContext ctx a (scratch+frames) 1
  have pb : TemplateBindings a pushed start limit scratch frames cursor := h.heap _
  have effects : FullFrames a initial scratch slots pushed.heap (setDepth model frames 1) :=
    source_frame_full full nowrap cap hj
  refine ⟨((pushed.set "frames" (Val.nat .size (frames+1))).set "i" (Val.nat .size (cursor+1))).set "i" (Val.nat .size (cursor+2)),?_,
    ((pb.set_frames _).set_cursor _).set_cursor _,effects⟩
  apply Exec.elseIf
  apply Exec.branch (fuel := 2) (b := false) (eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 0) read (by decide) (by decide) (by decide))
  apply Exec.branch dollar
  apply template_frame_source h 1 (by decide) (by omega) cap53 nowrap align
  apply exec_add_local pb.frames (by change frames < 2^64; omega) (by decide) (by decide)
    (by change frames+1 ≤ 9007199254740991; omega)
  apply exec_add_local (pb.set_frames _).cursor (by change cursor < 2^64; omega) (by decide) (by decide)
    (by change cursor+1 ≤ 9007199254740991; omega)
  have last := exec_add_local (ls := layouts) (p := templateProgram) ((pb.set_frames (frames+1)).set_cursor (cursor+1)).cursor
    (by change cursor+1 < 2^64; omega) (by decide : 1 < 2^64) (by decide : 1 ≤ IntTy.size.max) (by change cursor+1+1 ≤ 9007199254740991; omega) Exec.nil
  rw [show cursor+1+1 = cursor+2 by omega] at last
  exact last

end S6.Pilot
