import S6.ScanLine.ReadArmAdapters
import S6.ScanLine.TemplateArm
import S6.ScanLine.ColorArmJoint
import S6.ScanLine.PunctArm

/-!
[inferred] Templates retain scratch writes, hex colors retain their acceptance
selector, and punctuation retains depth changes at the same generic endpoint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — selected effectful and punctuation endpoints.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
variable {a : EntryInput} {origin c : Config} {s : Scope} {initial current : LexState}
  {start finish cursor available vendor : Nat} {byte : BitVec 8}

theorem template_selected (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available ScanSplit.Quoted.templateArm template := by
  have input : Inputs c (ScanSplit.Quoted.templateInput current.ntok cursor finish) := by
    intro pair member
    simp only [ScanSplit.Quoted.templateInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact invariant_inputs ready.inv _ (by simp [LexState.values])
    all_goals exact ready.input _ (by simp [routeInput])
  obtain ⟨tag,t,final,next,checked,effect,body,shared,fields,header,live,src,tokens,prefix_,lower,upper,cursorRead,kindRead,locals,beginIR⟩ :=
    template_arm_joint callees a c s current cursor finish ready.live ready.inv.1 ready.inv.2.1 ready.header ready.fields input
      ready.tokensRead ready.free ready.shared ready.inside ready.inv.2.2.2.2.2.2.1 (invariant_tail ready.inv) (invariant_prefix ready.inv)
  cases tag
  · exact .refused t final 6 checked effect.1 effect.2.1 body shared
  · obtain ⟨progress,kindIR,kindSource⟩ := kindRead rfl
    have afterShared : SharedStateAgree scanLineFn t.frame t.state final.context := by simpa only [effect.1] using shared
    have endIR : t.frame.read t.state "end@1289" = .ok (u64 finish) :=
      (effect.2.2.2.2.2.2.2.1 "end@1289" (by rw [Scan.scan_readonly]; simp [Scan.scanReadonly]) (by simp)).trans
        (ready.input ("end@1289",u64 finish) (by simp [routeInput]))
    have candidate := route_candidate ready live src tokens
      (pool_of_immutable ready.inv.2.2.1 effect.1 effect.2.2.2.2.2.1 checked.immutable) prefix_ progress upper (by decide : 4 ≤ 41) (by omega : current.depth ≤ current.depth+1)
      afterShared fields (locals.badRead.trans ready.badRead) cursorRead
      (beginIR.trans (ready.input ("begin@1610",u64 cursor) (by simp [routeInput]))) kindIR endIR
    exact .normal t final next 4 current.depth checked effect.1 effect.2.1 body shared candidate header fields locals kindSource

theorem color_selected (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available ScanSplit.Quoted.colorArm color := by
  have input : Inputs c (ScanSplit.Quoted.colorCaptureInput cursor cursor finish) := by
    intro pair member
    simp only [ScanSplit.Quoted.colorCaptureInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.input _ (by simp [routeInput])
  obtain ⟨accept,t,final,next,checked,effect,body,shared,fields,header,sourceEffect,live,inv,progress,upper,cursorRead,kindRead,beginIR⟩ :=
    color_arm_joint callees a c s initial current start finish cursor available ready.live ready.inv input ready.header ready.fields ready.beginRead ready.shared ready.inside
  cases accept
  · exact .refused t final 7 checked effect.1 effect.2.1 body shared
  · obtain ⟨kindIR,kindSource⟩ := kindRead rfl
    have locals := ArmLocals.of_effect sourceEffect (by simp) (by simp) (by simp)
    have memory : t.state.mem=c.state.mem := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1
    have init : t.state.initialized=c.state.initialized := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2
    have endIR : t.frame.read t.state "end@1289" = .ok (u64 finish) :=
      (effect.2.2.2.2.2.2.2.1 "end@1289" (by rw [Scan.scan_readonly]; simp [Scan.scanReadonly]) (by simp)).trans
        (ready.input ("end@1289",u64 finish) (by simp [routeInput]))
    have candidate := readonly_candidate ready effect.1 live memory init shared fields locals progress upper (by decide : 5 ≤ 41)
      cursorRead (beginIR.trans (ready.input ("begin@1610",u64 cursor) (by simp [routeInput]))) kindIR endIR
    exact .normal t final next 5 current.depth checked effect.1 effect.2.1 body shared candidate header fields locals kindSource

theorem punct_selected (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available ScanSplit.IdentPunct.punctSyntax punctuation := by
  have input : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.input _ (by simp [routeInput])
  have stateInput := shared_state_inputs ready.shared ready.fields ready.badRead
  have room : current.depth+1 ≤ 16777214 := by
    have hn : a.n ≤ 16777214 := ready.inv.1.1.1.1
    have bound : finish ≤ a.n := ready.inv.2.2.2.2.2.2.1
    have lower := ready.initialBounds.1
    have startBound : start ≤ cursor := ready.inv.2.2.2.2.1
    have charge : current.depth ≤ initial.depth+(cursor-start) := ready.inv.2.2.2.2.2.2.2.2.2.2.2.1
    have inside := ready.inside
    omega
  obtain ⟨refuse,next,t,final,afterState,checked,frame,callers,body,fields,header,shared,live,src,afterInput,kindRead,locals,beginIR,depthUpdate,heap,cursorRead,endPreserved⟩ :=
    punct_arm_joint callees a c s current (cursor-initial.base+1) cursor finish byte ready.live ready.inv.1 input ready.header ready.fields ready.badRead ready.byteRead
      ready.shared stateInput ready.inside ready.inv.2.2.2.2.2.2.1 room
  cases refuse
  · obtain ⟨progress,upper,kind,kindBound,kindIR,kindSource⟩ := kindRead rfl
    obtain ⟨depth,stateEq,depthBound⟩ := depthUpdate rfl
    subst afterState
    have memory : t.state.mem=c.state.mem := shared.1.trans ((congrArg State.mem heap).trans ready.shared.1.symm)
    have init : t.state.initialized=c.state.initialized := shared.2.1.trans ((congrArg State.initialized heap).trans ready.shared.2.1.symm)
    have afterShared : SharedStateAgree scanLineFn t.frame t.state final.context := by simpa only [frame] using shared
    have endIR : t.frame.read t.state "end@1289" = .ok (u64 finish) :=
      endPreserved.trans (ready.input ("end@1289",u64 finish) (by simp [routeInput]))
    have candidate := route_candidate ready live src (tokens_of_same_bytes ready.inv.2.1 frame memory init)
      (pool_of_same_bytes ready.inv.2.2.1 frame memory init) (tokenPrefix_of_same_bytes (invariant_prefix ready.inv) memory init)
      progress upper kindBound depthBound afterShared fields (locals.badRead.trans ready.badRead) (cursorRead rfl)
      (beginIR.trans (ready.input ("begin@1610",u64 cursor) (by simp [routeInput]))) kindIR endIR
    exact .normal t final next kind depth checked frame callers body shared candidate header fields locals kindSource
  · exact .refused t final 7 checked frame callers body shared

#print axioms template_selected
#print axioms color_selected
#print axioms punct_selected
end S6.ScanLine
