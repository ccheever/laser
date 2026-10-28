import S6.ScanLine.ColorSource
import S6.ScanLine.PunctAdvance
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorScalars

/-!
[inferred] Increment, exact hex loop and scalar count preparation compose with
all State fields unchanged, using the actual IR/source scopes and continuations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — color prefix joint.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules Scan ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem color_prefix_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (cursor finish : Nat) (live : LiveFrame scanLineFn c) (src : Source a c)
    (input : Inputs c (colorCaptureInput cursor cursor finish))
    (header : CursorScope a s cursor finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : cursor < finish) (bound : finish ≤ a.n) :
    ∃ (u : Config) (final : Scope) (next : Nat),
      CoreRules.Checked lexerS3 a (left colorArm) {c with todo := .stmt colorPost::c.todo} .normal [] u ∧
      u.frame = c.frame ∧ u.callers = c.callers ∧ CoreRules.ReadEffect quoteKeep c.frame c.state u.state ∧
      Prefix fullLayouts fullProgram [.addAssign (.local "i") (.num .size 1),hexLoop] s .normal final ∧
      LocalEffect ["i"] s final ∧ CursorScope a final next finish ∧
      SharedStateAgree scanLineFn c.frame u.state final.context ∧
      LiveFrame scanLineFn u ∧ Source a u ∧ Inputs u (colorPostInput cursor next finish) ∧
      cursor < next ∧ next ≤ finish ∧ u.todo = .stmt colorPost::c.todo := by
  have hn : a.n ≤ 16777214 := src.1.1.1
  let afterInit : Validator.Showcase.FragmentV1.Stmt := .seq (.seq colorLoop colorCapture) colorGuard
  let d0 := {c with todo := .stmt afterInit::.stmt colorPost::c.todo}
  have initInputs : Inputs d0 (colorEnv cursor finish) := by
    intro nv member
    simp only [colorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact input ("i@1393",u64 cursor) (by simp [colorCaptureInput])
    · exact input ("end@1289",u64 finish) (by simp [colorCaptureInput])
  obtain ⟨r,init,fr,er,ar⟩ := read_exec (c := d0) src (Split.live_todo live _) initInputs (color_init_run (by omega))
  have lr := read_live (Split.live_todo live d0.todo) fr (quote_scope init) er
  have sr := source_of_read src fr er
  let loopBase := {r with todo := .stmt colorCapture::.stmt colorGuard::.stmt colorPost::c.todo}
  have loopInputs : Inputs loopBase (colorEnv (cursor+1) finish) := by
    apply inputs_of_agrees ar
    intro nv member
    simp only [colorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> rfl
  let afterAdd := put s "i" (Val.nat .size (cursor+1))
  have addEffect : LocalEffect ["i"] s afterAdd := LocalEffect.put (by simp)
  have sharedR : SharedStateAgree scanLineFn loopBase.frame loopBase.state afterAdd.context := by
    rw [show loopBase.frame = c.frame from fr]
    exact shared_read_effect (addEffect.shared_scan (by simp) (by simp) shared)
      (restrict_read er (fun _ member => List.mem_append_left _ member))
  obtain ⟨v,final,loop,fv,ev,sourceLoop,sourceHeader,loopEffect,sharedV,nextRead,lower,upper⟩ :=
    hex_loop_joint callees a loopBase afterAdd (cursor+1) finish ⟨sr,Split.live_todo lr _,loopInputs⟩
      (header.put_cursor _) sharedR (by omega) bound
  let next := cursorEnd (fun i => hexByte (byteAt a loopBase.state.mem i)) (cursor+1) finish
  have frameVC : v.frame = c.frame := fv.trans fr
  have callersR : r.callers = c.callers := quote_scope (c := d0) (t := r) init
  have callersV : v.callers = r.callers := quote_scope (c := loopBase) (t := v) loop
  have prefixRead : CoreRules.ReadEffect quoteKeep c.frame c.state v.state :=
    er.trans (by simpa only [loopBase,fr,d0] using ev)
  have liveV := read_live live frameVC (callersV.trans callersR) prefixRead
  have srcV := source_of_read src frameVC prefixRead
  let captureBase := {v with todo := .stmt colorGuard::.stmt colorPost::c.todo}
  have captureInput : Inputs captureBase (colorCaptureInput cursor next finish) := by
    intro nv member
    simp only [colorCaptureInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact nextRead
    · have same : c.frame.read v.state "begin@1610" = c.frame.read c.state "begin@1610" :=
        prefixRead.1.2.2.2.2.2 "begin@1610" (by simp [quoteKeep,scanReadonly])
      rw [show captureBase.frame = c.frame from frameVC,same]
      exact input ("begin@1610",u64 cursor) (by simp [colorCaptureInput])
    · have same : c.frame.read v.state "end@1289" = c.frame.read c.state "end@1289" :=
        prefixRead.1.2.2.2.2.2 "end@1289" (by simp [quoteKeep,scanReadonly])
      rw [show captureBase.frame = c.frame from frameVC,same]
      exact input ("end@1289",u64 finish) (by simp [colorCaptureInput])
  obtain ⟨w,capture,fw,ew,aw⟩ := read_exec (c := captureBase) srcV (Split.live_todo liveV _) captureInput color_capture_run
  have liveW := read_live (Split.live_todo liveV captureBase.todo) fw (quote_scope capture) ew
  have srcW := source_of_read srcV fw ew
  let guardBase := {w with todo := .stmt colorPost::c.todo}
  have guardInput : Inputs guardBase (colorCaptureEnv cursor next finish) := by
    apply inputs_of_agrees aw
    intro nv member
    simp only [colorCaptureEnv,colorCaptureInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨u,guard,fu,eu,au⟩ := read_exec (c := guardBase) srcW (Split.live_todo liveW _) guardInput
    (color_guard_run (by omega) (by omega))
  have callersW : w.callers = v.callers := quote_scope (c := captureBase) (t := w) capture
  have callersU : u.callers = w.callers := quote_scope (c := guardBase) (t := u) guard
  have frameUC : u.frame = c.frame := fu.trans (fw.trans frameVC)
  have afterRead : CoreRules.ReadEffect quoteKeep v.frame v.state u.state :=
    ew.trans (by simpa only [guardBase,fw,captureBase] using eu)
  have preRead : CoreRules.ReadEffect quoteKeep c.frame c.state u.state :=
    prefixRead.trans (by simpa only [frameVC,captureBase] using afterRead)
  have callersUC := callersU.trans (callersW.trans (callersV.trans callersR))
  have postInput : Inputs u (colorPostInput cursor next finish) := by
    apply inputs_of_agrees au
    intro nv member
    simp only [colorPostInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> rfl
  have whole : CoreRules.Checked lexerS3 a (left colorArm) {c with todo := .stmt colorPost::c.todo} .normal [] u :=
    CoreRules.checked_seq init (CoreRules.checked_seq (CoreRules.checked_seq loop capture) guard)
  have source : Prefix fullLayouts fullProgram [.addAssign (.local "i") (.num .size 1),hexLoop] s .normal final :=
    add_local_size header.cursor header.writeCursor (by change cursor+1 ≤ 9007199254740991; omega) (by decide) sourceLoop
  have finalShared : SharedStateAgree scanLineFn c.frame u.state final.context := by
    have sharedV' : SharedStateAgree scanLineFn v.frame v.state final.context := by rw [fv]; exact sharedV
    have transferred := shared_read_effect sharedV' (restrict_read afterRead (fun _ member => List.mem_append_left _ member))
    simpa only [fv,loopBase,fr,d0] using transferred
  refine ⟨u,final,next,whole,frameUC,callersUC,preRead,source,addEffect.trans loopEffect,sourceHeader,finalShared,
    read_live live frameUC callersUC preRead,source_of_read src frameUC preRead,postInput,by omega,upper,?_⟩
  cases guard.segment <;> assumption

#print axioms color_prefix_joint
end S6.ScanLine
