import S6.ScanLine.VendorSource

/-!
[inferred] One generic assignment join completes the vendor prelude, retaining
the whole source caller and all scan inouts before token dispatch.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared vendor prelude join.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

private theorem copy_avoids : Avoids extra vendorCopy := by simp [Avoids,extra,vendorCopy_shape]
private theorem assign_avoids : Avoids extra vendorAssign := by simp [Avoids,extra,vendorAssign_shape]

theorem vendor_finish_joint (a : EntryInput) (c d : Config) (s : Scope) (value : Nat)
    (live : LiveFrame scanLineFn c) (src : Source a c)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (path : AllocReadPath lexerS3 a vendorKeep {c with todo := .stmt vendorCode::c.todo} d)
    (pending : d.todo = .stmt vendorCopy::.stmt vendorAssign::c.todo)
    (input : Inputs d [("$ifResult35",u64 value)])
    (sourceValue : ExprPath fullLayouts fullProgram vendorValue s (Val.nat .size value) s) :
    ∃ t, Checked lexerS3 a vendorCode c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      AllocReadEffect vendorKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram vendorPrelude s .normal (vendorFinal s value) ∧
      SharedStateAgree scanLineFn c.frame t.state (vendorFinal s value).context ∧
      LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] := by
  have dLive := alloc_path_live path (Split.live_todo live _)
  obtain ⟨copyEnv,copyRun,copyHas⟩ := vendor_copy_exec value
  have copyRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths vendorCopy copy_avoids _).trans copyRun
  obtain ⟨m,copyPath,mLive,mTodo,mAgree⟩ := finite_scalar_stage dLive pending input copyRun
  obtain ⟨assignEnv,assignRun,assignHas⟩ := vendor_assign_exec value
  have assignRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths vendorAssign assign_avoids _).trans assignRun
  obtain ⟨t,assignPath,tLive,tTodo,tAgree⟩ := finite_scalar_stage mLive mTodo (inputs_of_agrees mAgree copyHas) assignRun
  have whole := path.trans ((read_path_alloc copyPath (fun _ member => member)).trans
    (read_path_alloc assignPath (fun _ member => member)))
  have data := whole
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := data
  have readonly : AllocReadEffect Scan.scanReadonly c.frame c.state t.state :=
    alloc_effect_protect effect (fun n member => effect.params n (vendor_keep_scan n member))
  exact ⟨t,alloc_checked_normal whole tTodo,frame,callers,effect,vendor_source sourceValue,
    shared_alloc_read_effect (vendor_source_effect.shared_scan (by simp) (by simp) shared) readonly,
    tLive,alloc_path_source whole src,inputs_of_agrees tAgree assignHas⟩

#print axioms vendor_finish_joint
end S6.ScanLine
