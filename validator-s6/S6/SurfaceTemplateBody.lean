import S6.SurfaceTemplateQuote

-- @ref LLP 0002.003.001#8-the-s6-pilot — a shared source prefix and effect rules precede the selected branch certificate.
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

def templateBranchContext (ctx : Surface.Context) (byte depth : Nat) : Surface.Context :=
  (ctx.set "c" (Val.nat .u8 byte)).set "depth" (Val.nat .u32 depth)

theorem template_branch_bindings (h : TemplateBindings a ctx start limit scratch frames cursor) (byte depth : Nat) :
    TemplateBindings a (templateBranchContext ctx byte depth) start limit scratch frames cursor :=
  (h.set_aux "c" _ (by decide)).set_aux "depth" _ (by decide)

theorem template_body_enter (source : Source a ir) (tokens : Tokens a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (tail : TemplateTail a committed scratch slots)
    (full : FullFrames a initial scratch slots ir.state model)
    (known : model (frames-1) = some (BitVec.ofNat 32 depth)) (depthSmall : depth < 2^32)
    (positive : 1 ≤ frames) (small : frames ≤ slots) (more : cursor < limit) (hl : limit ≤ a.n)
    (escape : byteAt a snapshot cursor ≠ 92)
    (rest : Exec layouts templateProgram
      ((if depth == 0 then templateZero else templateNonzero) ++ [.addAssign (.local "i") (.num .size 1)])
      (templateBranchContext ctx (byteAt a snapshot cursor) depth) flow final) :
    Exec layouts templateProgram templateBody ctx flow final := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have byteSmall : byteAt a snapshot cursor < 256 := (snapshot _).isLt
  let cctx := ctx.set "c" (Val.nat .u8 (byteAt a snapshot cursor))
  have cbindings := (TemplateBindings.of_header h).set_aux "c" (Val.nat .u8 (byteAt a snapshot cursor)) (by decide)
  have ch : TemplateSourceHeader a ir cctx start limit scratch frames cursor := cbindings.header h.memory h.initialized
  have byte := template_byte_snapshot (p := templateProgram) (fuel := 0) source h same (show cursor < a.n+64 by omega)
  change Exec layouts templateProgram (.binding false "c" none (.index "b" (.var "i")) :: _) _ _ _
  apply Exec.binding byte
  apply Exec.branch (fuel := 2) (b := false)
    (by
      change Surface.eval layouts templateProgram 2 (ctx.set "c" (Val.nat .u8 (byteAt a snapshot cursor)))
        (.binary .eq (.var "c") (.num .u8 92)) = .ok (.bool false)
      exact (eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 0)
        (read_set_scalar ctx "c" .u8 _) byteSmall (by decide : 92 < 256) (by decide)).trans
        (by rw [show (byteAt a snapshot cursor == 92) = false from beq_eq_false_iff_ne.mpr escape]))
  apply Exec.binding (show Surface.eval layouts templateProgram 4 cctx (.element "toks" templateTop "start") = .ok (Val.nat .u32 depth) from
    template_depth_eval ch tokens tail full known positive small)
  apply Exec.branch (fuel := 2) (b := depth == 0)
    (eval_local_eq (ls := layouts) (p := templateProgram) (fuel := 0) (read_set_scalar cctx "depth" .u32 _) depthSmall (by decide) (by decide))
  exact rest

def SourceNext (a : EntryInput) (initial : State) (start limit scratch slots frames cursor : Nat)
    (model : Depths) (body : List Surface.Stmt) (ctx : Surface.Context) (flow : Surface.Flow) : Prop :=
  ∃ final, Exec layouts templateProgram body ctx flow final ∧
    TemplateBindings a final start limit scratch frames cursor ∧ FullFrames a initial scratch slots final.heap model

def SourceReturn (a : EntryInput) (initial : State) (scratch slots : Nat) (model : Depths)
    (body : List Surface.Stmt) (ctx : Surface.Context) (result : Option (BitVec 64)) : Prop :=
  ∃ final, Exec layouts templateProgram body ctx (.returned (.optionSize result)) final ∧
    FullFrames a initial scratch slots final.heap model

theorem source_frame_full (full : FullFrames a initial scratch slots ctx.heap model)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (cap : scratch+slots ≤ a.tokenCapacity) (hj : j < slots) :
    FullFrames a initial scratch slots (sourceHeap ctx.heap (frameModel a ctx.heap (scratch+j) depth)) (setDepth model j depth) := by
  apply full_frames_transport (s := frameModel a ctx.heap (scratch+j) depth) _ rfl rfl
  apply full_frames_update full nowrap cap hj
  · exact storeToken_effect nowrap (by omega)
  · exact storeToken_initialized nowrap (by omega)
  · exact storeToken_read nowrap (by omega)

theorem source_depth_full (full : FullFrames a initial scratch slots ctx.heap model)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (cap : scratch+slots ≤ a.tokenCapacity) (hj : j < slots)
    (known : model j = some oldDepth) :
    FullFrames a initial scratch slots
      (sourceHeap ctx.heap (storedState ctx.heap (tokenBuffer a) (tokenField "start" 0)
        (tokenAddress a (scratch+j) 0) (.bits .w32 depth) default)) (setDepth model j depth) := by
  let stored := storedState ctx.heap (tokenBuffer a) (tokenField "start" 0) (tokenAddress a (scratch+j) 0) (.bits .w32 depth) default
  have effect := depth_store_byte a ctx.heap (scratch+j) depth default nowrap (by omega : scratch+j < a.tokenCapacity)
  obtain ⟨_,init,read⟩ := full.2.1 j oldDepth known
  apply full_frames_transport (s := stored) _ rfl rfl
  apply full_frames_update full nowrap cap hj effect
  · intro off hoff
    exact effect.2.1 _ (init off hoff)
  · exact (depth_store_read_full a ctx.heap (scratch+j) depth default nowrap (by omega)).trans (by rw [read])

end S6.Pilot
