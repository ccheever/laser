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
    (rest : TemplateReplay layouts templateProgram ss (sourceFrameContext ctx a (scratch+frames) (BitVec.ofNat 32 d)) flow final) :
    TemplateReplay layouts templateProgram (templateFrame d :: ss) ctx flow final := by
  apply frame_invoke_path (index := scratch+frames) (depth := BitVec.ofNat 32 d)
  · exact pure_nat_add (PureValue.var (read_reserve_scalar ctx "scratch" _ h.scratch)) (PureValue.var (read_reserve_scalar ctx "frames" _ h.frames))
      (by change scratch < 2^64; omega) (by change frames < 2^64; omega)
      (by change scratch+frames ≤ 9007199254740991; omega)
  · exact PureValue.num (by change d ≤ 4294967295; omega)
  · exact buffer_read h.tokens
  · exact h.unreserved
  · exact cap
  · exact nowrap
  · exact align
  · exact rest

theorem template_zero_plain_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 byte)) (small : byte < 256) (tick : byte ≠ 96)
    (dollar : PureValue layouts templateProgram ctx (.binary .andThen (.binary .eq (.var "c") (.num .u8 36))
        (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 123))) (.bool false))
    (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext a initial start limit scratch slots frames (cursor+1) model
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  refine ⟨ctx.set "i" (Val.nat .size (cursor+1)),?_,h.set_cursor _,full⟩
  apply TemplateReplay.elseIf
  apply TemplateReplay.branch (b := false)
    (pure_local_eq_false read small (by decide : 96 < 256) (by decide) tick)
  apply TemplateReplay.branch dollar
  exact TemplateReplay.add_local h.cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound TemplateReplay.nil

theorem template_zero_pop_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 96)) (many : 1 < frames) (fs : frames < 2^53)
    (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext a initial start limit scratch slots (frames-1) (cursor+1) model
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  refine ⟨(ctx.set "frames" (Val.nat .size (frames-1))).set "i" (Val.nat .size (cursor+1)),?_,
    (h.set_frames _).set_cursor _,full⟩
  apply TemplateReplay.elseIf
  apply TemplateReplay.branch (b := true) (pure_local_eq (ls := layouts) (p := templateProgram) read (by decide) (by decide) (by decide))
  apply TemplateReplay.sub_local h.frames (by change frames < 2^64; omega) (by decide) (by decide) (by omega)
  apply TemplateReplay.branch (b := false)
    (pure_local_eq_false (read_set_scalar ctx "frames" .size _) (by change frames-1 < 2^64; omega) (by decide : 0 < 2^64) (by decide) (by omega))
  exact TemplateReplay.add_local (h.set_frames _).cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound TemplateReplay.nil

theorem template_zero_close_source (h : TemplateBindings a ctx start limit scratch 1 cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 96)) (bound : cursor+1 ≤ 9007199254740991) :
    SourceReturn a initial scratch slots model
      (templateZero ++ [.addAssign (.local "i") (.num .size 1)]) ctx (some (BitVec.ofNat 64 (cursor+1))) := by
  refine ⟨ctx.set "frames" (Val.nat .size 0),?_,full⟩
  apply TemplateReplay.elseIf
  apply TemplateReplay.branch (b := true) (pure_local_eq (ls := layouts) (p := templateProgram) read (by decide) (by decide) (by decide))
  apply TemplateReplay.sub_local h.frames (by decide) (by decide) (by decide) (by decide)
  apply TemplateReplay.branch (b := true)
    (pure_local_eq (ls := layouts) (p := templateProgram) (read_set_scalar ctx "frames" .size _) (by decide) (by decide) (by decide))
  apply TemplateReplay.earlyReturn
  exact PureValue.someSize (pure_nat_add (PureValue.var (h.set_frames 0).cursor) (PureValue.num (by decide))
    (by change cursor < 2^64; omega) (by decide) bound)

theorem template_zero_push_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 36))
    (dollar : PureValue layouts templateProgram ctx (.binary .andThen (.binary .eq (.var "c") (.num .u8 36))
        (.binary .eq (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) (.num .u8 123))) (.bool true))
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
  apply TemplateReplay.elseIf
  apply TemplateReplay.branch (b := false) (pure_local_eq (ls := layouts) (p := templateProgram) read (by decide) (by decide) (by decide))
  apply TemplateReplay.branch dollar
  apply template_frame_source h 1 (by decide) (by omega) cap53 nowrap align
  apply TemplateReplay.add_local pb.frames (by change frames < 2^64; omega) (by decide) (by decide)
    (by change frames+1 ≤ 9007199254740991; omega)
  apply TemplateReplay.add_local (pb.set_frames _).cursor (by change cursor < 2^64; omega) (by decide) (by decide)
    (by change cursor+1 ≤ 9007199254740991; omega)
  have last := TemplateReplay.add_local (layouts := layouts) (p := templateProgram) ((pb.set_frames (frames+1)).set_cursor (cursor+1)).cursor
    (by change cursor+1 < 2^64; omega) (by decide : 1 < 2^64) (by decide : 1 ≤ IntTy.size.max) (by change cursor+1+1 ≤ 9007199254740991; omega) TemplateReplay.nil
  rw [show cursor+1+1 = cursor+2 by omega] at last
  simpa only [List.append_eq,List.nil_append] using last

end S6.Pilot
