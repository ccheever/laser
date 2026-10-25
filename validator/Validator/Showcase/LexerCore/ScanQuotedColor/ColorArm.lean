import Validator.Showcase.LexerCore.ScanQuotedColor.ColorScalars
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostTotal
import Validator.Showcase.LexerCore.ScanQuotedColor.Finish

/-!
[inferred] Compose the frozen color arm, retaining the scan invariant at acceptance or refusal.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked hex loop and two scoped lookahead calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem alloc_effect (live : LiveFrame LaserFragment.fn_934 c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : Hoare.AllocReadEffect routeKeep c.frame c.state t.state) :
    Effect LaserFragment.fn_934 c t (fun _ => False) := by
  refine ⟨frame,callers,effect.grows,effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh,
    (fun _ _ => ⟨congrFun effect.memory _,congrFun effect.initialized _⟩),?_,effect.outside,?_,?_⟩
  · intro addr initialized
    simpa only [effect.initialized] using initialized
  · intro name member _
    rw [frame]
    apply effect.params name
    rw [scan_readonly] at member
    exact List.mem_append_left _ (List.mem_append_left _ member)
  · obtain ⟨delta,trace,noWrites⟩ := effect.reads
    refine ⟨delta,trace,?_⟩
    intro e he hw j hj
    have zero := noWrites e he hw
    omega

 theorem color_arm_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available byte : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (held : Held c byte cursor finish initial.base) (inside : cursor < finish) :
    ∃ t exit values next, Checked lexerS3 a colorArm c exit values t ∧
      Path a initial start finish {c with todo := .stmt colorArm :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish next available ∧
      Held t byte cursor finish initial.base ∧
      ((exit = .normal ∧ values = [] ∧ cursor < next ∧ t.frame.read t.state "kind@1773" = .ok (u32 5)) ∨
        ∃ code, exit = .returned ∧ values = [u32 code] ∧ 3 ≤ code ∧ code ≤ 7) ∧
      (exit = .normal → t.todo = c.todo) := by
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  let afterInit : Stmt := .seq (.seq colorLoop colorCapture) colorGuard
  let d0 := {c with todo := .stmt afterInit :: .stmt colorPost :: c.todo}
  have input : Inputs d0 (colorEnv cursor finish) := by
    intro nv hn
    simp only [colorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact held ("end@1289",u64 finish) (by simp [Held])
  obtain ⟨r,init,fr,er,ar⟩ := read_exec (c := d0) inv.1 (Split.live_todo live _) input
    (color_init_run (by have := inv.2.2.2.2.2.2.1; omega))
  have lr := read_live (Split.live_todo live d0.todo) fr (quote_scope init) er
  have sr := source_of_read inv.1 fr er
  let loopBase := {r with todo := .stmt colorCapture :: .stmt colorGuard :: .stmt colorPost :: c.todo}
  have loopInputs : Inputs loopBase (colorEnv (cursor+1) finish) := by
    apply inputs_of_agrees ar
    intro nv hn
    simp only [colorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl <;> rfl
  obtain ⟨v,next,loop,fv,ev,factsV,lower,upper⟩ := color_loop a loopBase (cursor+1) finish
    ⟨sr,Split.live_todo lr _,loopInputs⟩ (by omega) inv.2.2.2.2.2.2.1
  have frameVC : v.frame = c.frame := fv.trans fr
  have callersR : r.callers = c.callers := quote_scope (c := d0) (t := r) init
  have callersV : v.callers = r.callers := quote_scope (c := loopBase) (t := v) loop
  have prefixRead : ReadEffect quoteKeep c.frame c.state v.state :=
    er.trans (by simpa only [loopBase,fr,d0] using ev)
  have heldV : Held v byte cursor finish initial.base := inputs_of_read held frameVC prefixRead (by
    intro nv hn
    simp only [Held,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> simp [quoteKeep,scanReadonly])
  let captureBase := {v with todo := .stmt colorGuard :: .stmt colorPost :: c.todo}
  have captureInput : Inputs captureBase (colorCaptureInput cursor next finish) := by
    intro nv hn
    simp only [colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl
    · exact factsV.inputs ("i@1393",u64 next) (by simp [colorEnv])
    · exact heldV ("begin@1610",u64 cursor) (by simp [Held])
    · exact heldV ("end@1289",u64 finish) (by simp [Held])
  obtain ⟨w,capture,fw,ew,aw⟩ := read_exec (c := captureBase) factsV.source
    (Split.live_todo factsV.live _) captureInput color_capture_run
  have liveW := read_live (Split.live_todo factsV.live captureBase.todo) fw (quote_scope capture) ew
  have srcW := source_of_read factsV.source fw ew
  let guardBase := {w with todo := .stmt colorPost :: c.todo}
  have guardInput : Inputs guardBase (colorCaptureEnv cursor next finish) := by
    apply inputs_of_agrees aw
    intro nv hn
    simp only [colorCaptureEnv,colorCaptureInput,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨u,guard,fu,eu,au⟩ := read_exec (c := guardBase) srcW (Split.live_todo liveW _) guardInput
    (color_guard_run (by omega) (by have := inv.2.2.2.2.2.2.1; omega))
  have callersW : w.callers = v.callers := quote_scope (c := captureBase) (t := w) capture
  have callersU : u.callers = w.callers := quote_scope (c := guardBase) (t := u) guard
  have frameUC : u.frame = c.frame := fu.trans (fw.trans frameVC)
  have preRead : ReadEffect quoteKeep c.frame c.state u.state := prefixRead.trans
    (by simpa only [captureBase,frameVC] using ew.trans (by simpa only [guardBase,fw,captureBase] using eu))
  have callersUC : u.callers = c.callers := callersU.trans (callersW.trans (callersV.trans callersR))
  have liveU := read_live live frameUC callersUC preRead
  have cursorU : u.frame.read u.state "i@1393" = .ok (u64 next) := au _ _ rfl
  have invU := invariant_of_read_cursor inv frameUC preRead
    (by intro name hn; exact List.mem_append_left _ hn) (by omega) upper cursorU
  have heldU : Held u byte cursor finish initial.base := inputs_of_read held frameUC preRead (by
    intro nv hn
    simp only [Held,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> simp [quoteKeep,scanReadonly])
  let postBase := {u with todo := c.todo}
  have postInput : Inputs postBase (colorPostInput cursor next finish) := by
    apply inputs_of_agrees au
    intro nv hn
    simp only [colorPostInput,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨env,flow,run,result⟩ := color_post_total a u.state.mem cursor next finish (next-cursor-1)
    (by omega) upper inv.2.2.2.2.2.2.1 inv.1.1.1.1
  obtain ⟨t,post,ft,et,agreeT⟩ := color_at_exec a helpers postBase initial current start finish next available
    (Split.live_todo liveU _) invU postInput run
  have callersT : t.callers = u.callers := quote_scope (c := postBase) (t := t) post
  have liveT := liveU.after ft callersT et.grows
    (et.fresh (fun b hb => (liveU.bounds b hb).1) liveU.fresh)
  have invT := invariant_alloc invU ft et
  have heldT : Held t byte cursor finish initial.base := by
    apply heldU.congr ft
    intro name value hn
    rw [ft]
    apply et.params name
    simp only [Held,List.mem_cons,List.mem_nil_iff,or_false,Prod.mk.injEq] at hn
    rcases hn with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> simp [routeKeep,scanKeep,scanReadonly]
  have loopCapture : Checked lexerS3 a (.seq colorLoop colorCapture)
      {r with todo := .stmt colorGuard :: .stmt colorPost :: c.todo} .normal [] w := checked_seq loop capture
  have after : Checked lexerS3 a afterInit {r with todo := .stmt colorPost :: c.todo} .normal [] u :=
    checked_seq loopCapture guard
  have pre : Checked lexerS3 a (.seq colorInit afterInit) {c with todo := .stmt colorPost :: c.todo} .normal [] u :=
    checked_seq init after
  have whole : Checked lexerS3 a colorArm c flow.exit flow.values t := by
    rw [color_arm_shape]
    exact checked_seq pre post
  have preEffect : Effect LaserFragment.fn_934 c u (fun _ => False) := effect_of_read live frameUC callersUC
    (read_restrict preRead (by intro name hn; rw [scan_readonly] at hn; exact List.mem_append_left _ hn))
  have postEffect : Effect LaserFragment.fn_934 u t (fun _ => False) := alloc_effect liveU ft callersT et
  have path : Path a initial start finish {c with todo := .stmt colorArm :: c.todo} t :=
    ⟨whole.count,whole.segment.path,whole.safe,whole.immutable,
      ((preEffect.trans postEffect).weaken (by intro _ h; cases h)).allow_mutable (by simp)⟩
  refine ⟨t,_,_,next,whole,path,liveT,invT,heldT,?_,?_⟩
  · rcases result with ⟨rfl,kind⟩ | rfl
    · exact Or.inl ⟨rfl,rfl,by omega,agreeT _ _ kind⟩
    · exact Or.inr ⟨7,rfl,rfl,by decide,by decide⟩
  · rcases result with ⟨rfl,_⟩ | rfl
    · intro _; cases whole.segment <;> assumption
    · intro h; cases h

#print axioms color_arm_checked
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
