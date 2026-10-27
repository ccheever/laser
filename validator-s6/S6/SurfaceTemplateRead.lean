import S6.SurfaceScalar
import S6.SurfaceTemplateFacts

-- @ref LLP 0002.003.001#8-the-s6-pilot — separate address, initialization and value correspondence before branch replay.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context}
variable {start limit scratch frames cursor slots committed fuel i : Nat} {initial : State} {model : Depths} {depth : BitVec 32}

theorem token_start_surface (a : EntryInput) (ctx : Surface.Context) (i : Nat)
    (buf : ctx.buffer "toks" = .ok (tokenBuffer a)) (hi : i < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (initialized : ∀ off, off < 16 → ctx.heap.initialized (a.tokens+BitVec.ofNat 64 (16*i+off)) = true) :
    address layouts ctx "toks" i "start" false =
      .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0) := by
  have ix : i < 2^64 := by omega
  have range : initializedRange ctx.heap (tokenAddress a i 0) 4 = true := by
    apply List.all_eq_true.mpr
    intro j hj
    have he : tokenAddress a i 0+BitVec.ofNat 64 j = a.tokens+BitVec.ofNat 64 (16*i+j) := by
      rw [token_address_base]
      simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [he]
    exact initialized j (by have := List.mem_range.mp hj; omega)
  have bound : a.tokens.toNat+i*16+4 ≤ 2^64 := by omega
  simp only [address,buf,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have layout : (memoryProgram layouts).layout "Token" = .ok tokenLayout := rfl
  have fbuf : (Frame.mk "" [] [{tokenBuffer a with name := "toks"}] []).buffer "toks" = .ok (tokenBuffer a) := rfl
  unfold accessAddress
  rw [fbuf]
  simp only [Bind.bind,Except.bind]
  rw [show (tokenBuffer a).layout = "Token" from rfl,layout]
  simp only [show tokenLayout.valid = true from rfl,
    Bool.not_true,Bool.false_eq_true,↓reduceIte,
    show tokenLayout.fields.find? (·.name == "start") = some (tokenField "start" 0) from rfl,
    Option.toExcept,Validator.Showcase.FragmentV1.eval,Value.asNat,
    Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt ix,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
  have rg : initializedRange ctx.heap (BitVec.ofNat 64 (a.tokens.toNat+i*16)) 4 = true := by
    simpa only [tokenAddress,Nat.add_zero] using range
  simp [tokenLayout,tokenField,tokenBuffer,Ty.bytes,Width.bits,Nat.add_zero,
    hi,nowrap,align,bound,rg,decide_true,Bool.true_and,beq_self_eq_true,tokenAddress,↓reduceIte]

theorem template_top_eval
    (rs : ctx.read "scratch" = .ok (Val.nat .size scratch))
    (rf : ctx.read "frames" = .ok (Val.nat .size frames))
    (positive : 1 ≤ frames) (bound : scratch+frames ≤ IntTy.size.max) :
    Surface.eval layouts p (fuel+3) ctx templateTop = .ok (Val.nat .size (scratch+frames-1)) := by
  have add : Surface.eval layouts p (fuel+2) ctx
      (.binary .add (.var "scratch") (.var "frames")) = .ok (Val.nat .size (scratch+frames)) := by
    rw [eval_nat_binary (fuel := fuel+1) (lhs := .var "scratch") (rhs := .var "frames") .add (by intro h; cases h) (by intro h; cases h) rs rf (by change scratch < 2^64; have : IntTy.size.max = 9007199254740991 := rfl; omega)
      (by change frames < 2^64; have : IntTy.size.max = 9007199254740991 := rfl; omega)]
    simp only [bound,↓reduceIte]
  change Surface.eval layouts p (fuel+3) ctx (.binary .sub (.binary .add (.var "scratch") (.var "frames")) (.num .size 1)) = _
  rw [show fuel+3 = (fuel+2)+1 by omega]
  rw [eval_nat_binary (fuel := fuel+2) .sub (by intro h; cases h) (by intro h; cases h) add (eval_num (k := .size) (n := 1) (by decide))
    (by change scratch+frames < 2^64; have : IntTy.size.max = 9007199254740991 := rfl; omega) (by decide)]
  simp only [show 1 ≤ scratch+frames by omega,↓reduceIte]

theorem token_depth_eval (integer : Surface.eval layouts p fuel ctx idx = .ok (Val.nat .size i))
    (hi : i < 2^64)
    (addr : address layouts ctx "toks" i "start" false =
      .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0))
    (read : (readToken ctx.heap.mem a.tokens i).start = depth) :
    Surface.eval layouts p (fuel+1) ctx (.element "toks" idx "start") =
      .ok (.scalar .u32 (.bits .w32 depth)) := by
  rw [Surface.eval,integer]
  simp only [nat_value .size i hi,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,addr]
  change Except.ok (Val.scalar .u32 ((tokenField "start" 0).ty.read ctx.heap.mem (tokenAddress a i 0))) = _
  rw [token_start_value,read]

theorem template_depth_eval (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (tokens : Tokens a ir) (tail : TemplateTail a committed scratch slots)
    (full : FullFrames a initial scratch slots ir.state model)
    (known : model (frames-1) = some depth) (positive : 1 ≤ frames) (small : frames ≤ slots) :
    Surface.eval layouts p (fuel+4) ctx (.element "toks" templateTop "start") =
      .ok (.scalar .u32 (.bits .w32 depth)) := by
  have hc := tail.2.1
  have cap := tail.2.2
  have he : scratch+(frames-1) = scratch+frames-1 := by omega
  obtain ⟨_,initialized,read⟩ := full.2.1 (frames-1) depth known
  rw [he] at initialized read
  apply token_depth_eval (template_top_eval (template_read_scratch h) (template_read_frames h) positive
      (by change scratch+frames ≤ 9007199254740991; omega)) (by omega)
  · apply token_start_surface a ctx _ h.tokens (by omega) (token_nowrap tokens)
      ((tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2)
    simpa only [h.initialized] using initialized
  · rw [h.memory,read]

#print axioms template_depth_eval
end S6.Pilot
