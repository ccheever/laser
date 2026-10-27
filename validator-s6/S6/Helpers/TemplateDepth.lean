import S6.Helpers.TemplateBranches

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

theorem template_depth_store_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (positive : 1 ≤ frames) (cap : scratch+frames ≤ a.tokenCapacity) (cap53 : a.tokenCapacity < 2^53)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (value : PureValue (loans := loans) layouts templateProgram ctx rhs (.scalar .u32 (.bits .w32 depth)))
    (rest : TemplateReplay (loans := loans) layouts templateProgram ss (sourceDepthContext ctx a (scratch+frames-1) depth) flow final) :
    TemplateReplay (loans := loans) layouts templateProgram (.set (.element "toks" templateTop "start") rhs :: ss) ctx flow final := by
  apply TemplateReplay.store (loans := loans) (index := scratch+frames-1) (raw := .bits .w32 depth)
  · exact pure_template_top (loans := loans) h.scratch h.frames positive (by change scratch+frames ≤ 9007199254740991; omega)
  · omega
  · exact token_address_surface a ctx _ "start" _ h.tokens (by rfl) (by omega) nowrap align
  · exact value
  · rfl
  · exact rest

theorem template_depth_up_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 123)) (rd : ctx.read "depth" = .ok (Val.nat .u32 depth))
    (known : model (frames-1) = some (BitVec.ofNat 32 depth)) (positive : 1 ≤ frames) (small : frames ≤ slots)
    (cap : scratch+slots ≤ a.tokenCapacity) (cap53 : a.tokenCapacity < 2^53)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (db : depth+1 ≤ 4294967295) (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext (loans := loans) a initial start limit scratch slots frames (cursor+1) (setDepth model (frames-1) (BitVec.ofNat 32 (depth+1)))
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  let stored := sourceDepthContext ctx a (scratch+frames-1) (BitVec.ofNat 32 (depth+1))
  have sb : TemplateBindings a stored start limit scratch frames cursor := h.heap _
  have effects : FullFrames a initial scratch slots stored.heap (setDepth model (frames-1) (BitVec.ofNat 32 (depth+1))) := by
    have he : scratch+(frames-1) = scratch+frames-1 := by omega
    simpa only [stored,sourceDepthContext,he] using (source_depth_full (ctx := ctx) full nowrap cap (by omega : frames-1 < slots) known (depth := BitVec.ofNat 32 (depth+1)))
  refine ⟨stored.set "i" (Val.nat .size (cursor+1)),?_,sb.set_cursor _,effects⟩
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := true) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply template_depth_store_source (loans := loans) h positive (by omega) cap53 nowrap align
    (pure_nat_add (loans := loans) (lhs := .var "depth") (rhs := .num .u32 1) (PureValue.var (loans := loans) rd) (PureValue.num (loans := loans) (by decide)) (by change depth < 2^32; omega) (by decide) db)
  exact TemplateReplay.add_local (loans := loans) sb.cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound (TemplateReplay.nil (loans := loans))

theorem template_depth_pop_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 125)) (rd : ctx.read "depth" = .ok (Val.nat .u32 1))
    (positive : 1 ≤ frames) (fs : frames < 2^53) (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext (loans := loans) a initial start limit scratch slots (frames-1) (cursor+1) model
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  refine ⟨(ctx.set "frames" (Val.nat .size (frames-1))).set "i" (Val.nat .size (cursor+1)),?_,
    (h.set_frames _).set_cursor _,full⟩
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := true) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.branch (loans := loans) (b := true) (pure_local_eq (loans := loans) rd (by decide) (by decide) (by decide))
  apply TemplateReplay.sub_local (loans := loans) h.frames (by change frames < 2^64; omega) (by decide) (by decide) positive
  exact TemplateReplay.add_local (loans := loans) (h.set_frames _).cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound (TemplateReplay.nil (loans := loans))

theorem template_depth_down_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 125)) (rd : ctx.read "depth" = .ok (Val.nat .u32 depth))
    (known : model (frames-1) = some (BitVec.ofNat 32 depth)) (positive : 1 ≤ frames) (small : frames ≤ slots)
    (cap : scratch+slots ≤ a.tokenCapacity) (cap53 : a.tokenCapacity < 2^53)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (db : 1 < depth) (ds : depth < 2^32) (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext (loans := loans) a initial start limit scratch slots frames (cursor+1) (setDepth model (frames-1) (BitVec.ofNat 32 (depth-1)))
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  let stored := sourceDepthContext ctx a (scratch+frames-1) (BitVec.ofNat 32 (depth-1))
  have sb : TemplateBindings a stored start limit scratch frames cursor := h.heap _
  have effects : FullFrames a initial scratch slots stored.heap (setDepth model (frames-1) (BitVec.ofNat 32 (depth-1))) := by
    have he : scratch+(frames-1) = scratch+frames-1 := by omega
    simpa only [stored,sourceDepthContext,he] using (source_depth_full (ctx := ctx) full nowrap cap (by omega : frames-1 < slots) known (depth := BitVec.ofNat 32 (depth-1)))
  refine ⟨stored.set "i" (Val.nat .size (cursor+1)),?_,sb.set_cursor _,effects⟩
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := true) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.branch (loans := loans) (b := false)
    (pure_local_eq_false (loans := loans) rd ds (by decide : 1 < 2^32) (by decide) (by omega))
  apply template_depth_store_source (loans := loans) h positive (by omega) cap53 nowrap align
    (pure_nat_sub (loans := loans) (lhs := .var "depth") (rhs := .num .u32 1) (PureValue.var (loans := loans) rd) (PureValue.num (loans := loans) (by decide)) ds (by decide) (by omega))
  exact TemplateReplay.add_local (loans := loans) sb.cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound (TemplateReplay.nil (loans := loans))

theorem template_depth_push_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 96))
    (hj : frames < slots) (cap : scratch+slots ≤ a.tokenCapacity) (cap53 : a.tokenCapacity < 2^53)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext (loans := loans) a initial start limit scratch slots (frames+1) (cursor+1) (setDepth model frames 0)
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  let pushed := sourceFrameContext ctx a (scratch+frames) 0
  have pb : TemplateBindings a pushed start limit scratch frames cursor := h.heap _
  have effects : FullFrames a initial scratch slots pushed.heap (setDepth model frames 0) := source_frame_full full nowrap cap hj
  refine ⟨(pushed.set "frames" (Val.nat .size (frames+1))).set "i" (Val.nat .size (cursor+1)),?_,
    (pb.set_frames _).set_cursor _,effects⟩
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := true) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply template_frame_source (loans := loans) h 0 (by decide) (by omega) cap53 nowrap align
  apply TemplateReplay.add_local (loans := loans) pb.frames (by change frames < 2^64; omega) (by decide) (by decide)
    (by change frames+1 ≤ 9007199254740991; omega)
  exact TemplateReplay.add_local (loans := loans) (pb.set_frames _).cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound (TemplateReplay.nil (loans := loans))

theorem template_depth_plain_source (h : TemplateBindings a ctx start limit scratch frames cursor)
    (full : FullFrames a initial scratch slots ctx.heap model)
    (read : ctx.read "c" = .ok (Val.nat .u8 byte)) (small : byte < 256)
    (brace : byte ≠ 123) (close : byte ≠ 125) (tick : byte ≠ 96) (quote : byte ≠ 34)
    (bound : cursor+1 ≤ 9007199254740991) :
    SourceNext (loans := loans) a initial start limit scratch slots frames (cursor+1) model
      (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx .normal := by
  refine ⟨ctx.set "i" (Val.nat .size (cursor+1)),?_,h.set_cursor _,full⟩
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq_false (loans := loans) read small (by decide : 123 < 256) (by decide) brace)
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq_false (loans := loans) read small (by decide : 125 < 256) (by decide) close)
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq_false (loans := loans) read small (by decide : 96 < 256) (by decide) tick)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq_false (loans := loans) read small (by decide : 34 < 256) (by decide) quote)
  exact TemplateReplay.add_local (loans := loans) h.cursor (by change cursor < 2^64; omega) (by decide) (by decide) bound (TemplateReplay.nil (loans := loans))

theorem template_depth_quote_enter (read : ctx.read "c" = .ok (Val.nat .u8 34))
    (run : TemplateReplay (loans := loans) layouts templateProgram (templateQuote ++ [.addAssign (.local "i") (.num .size 1)]) ctx flow final) :
    TemplateReplay (loans := loans) layouts templateProgram (templateNonzero ++ [.addAssign (.local "i") (.num .size 1)]) ctx flow final := by
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.elseIf (loans := loans)
  apply TemplateReplay.branch (loans := loans) (b := false) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  apply TemplateReplay.branch (loans := loans) (b := true) (pure_local_eq (loans := loans) read (by decide) (by decide) (by decide))
  exact run

end S6.Pilot.ScopeTemplate
