import S6.ScanLine.ReadIR
import Validator.Showcase.LexerCore.ScanDecimal.OverflowStart

/-!
[inferred] Retain the complete read effect at the actual overflow-call ingress.
Only generic stage/sequence/branch rules and the existing S3 certificates are used.
-- @ref LLP 0002.003.001#8-the-s6-pilot — real numeric helper-call boundary.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanDecimal
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
attribute [local simp] stableKeep Scan.scanKeep

theorem number_env_kept (nv : Name × Value) (member : nv ∈ numberEnv begin cursor finish) : nv.1 ∈ stableKeep := by
  simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl <;> simp [stableKeep,Scan.scanKeep,Scan.scanReadonly]

theorem number_overflow_head (a : EntryInput) (c : Config) (begin cursor finish : Nat) (tail : List Task)
    (live : LiveFrame scanLineFn c) (src : Source a c) (known : Inputs c (numberEnv begin cursor finish))
    (exponentRead : Inputs c [("exponent@2293",.bool true)])
    (pending : c.todo = .stmt overflow::tail) :
    ∃ h, CoreRules.ReadPath lexerS3 a stableKeep c h ∧ LiveFrame scanLineFn h ∧ Source a h ∧
      Inputs h (numberEnv begin cursor finish) ∧
      Inputs h [(Scan.numberSite.firstArgument,u64 begin),(Scan.numberSite.lastArgument,u64 cursor)] ∧
      h.todo = .stmt Scan.numberStatement::.stmt overflowCopy::
        .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip::tail := by
  let branches : List Task := .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip::tail
  let entry := {c with todo := .stmt overflowPrep::branches}
  have enter : step lexerS3 c = .next entry := by rw [←Split.restore_todo pending]; rfl
  have enterPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep c enter
  let first := {c with todo := .stmt overflowFirst::.stmt (.seq overflowSecond overflowLook)::branches}
  have splitFirst : step lexerS3 entry = .next first := rfl
  have firstPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep entry splitFirst
  have firstRun : stableExec a c.state.mem [("exponent@2293",.bool true)] overflowFirst =
      .ok ([("$shortCircuitLeft202",.bool true),("exponent@2293",.bool true)],.normal) := by
    change Hoare.Symbolic.execControl _ _ _ _ _ _ = _
    number_cert
  obtain ⟨u,uPath,uLive,uSrc,uTodo,uAgree⟩ := finite_read_stage
    (c := first) (Split.live_todo live _) src rfl exponentRead firstRun
  have uKnown := read_path_inputs uPath known number_env_kept
  let second := {u with todo := .stmt overflowSecond::.stmt overflowLook::branches}
  have splitSecond : step lexerS3 u = .next second := by rw [←Split.restore_todo uTodo]; rfl
  have secondPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep u splitSecond
  have leftInput : Inputs second [("$shortCircuitLeft202",.bool true)] := by
    intro nv member
    have same := List.mem_singleton.mp member
    subst nv
    exact uAgree _ _ (by simp [Hoare.Symbolic.read,List.find?,Option.toExcept])
  have secondRun : stableExec a u.state.mem [("$shortCircuitLeft202",.bool true)] overflowSecond =
      .ok ([("$shortCircuitResult203",.bool true),("$shortCircuitLeft202",.bool true)],.normal) := by
    change Hoare.Symbolic.execControl _ _ _ _ _ _ = _
    number_cert
  obtain ⟨v,vPath,vLive,vSrc,vTodo,vAgree⟩ := finite_read_stage
    (c := second) (Split.live_todo uLive _) uSrc rfl leftInput secondRun
  have vKnown := read_path_inputs vPath uKnown number_env_kept
  let look := {v with todo := .stmt .skip::.branch (.local "$shortCircuitLeft202") overflowCallArm .skip::branches}
  have lookStep : step lexerS3 v = .next look := by rw [←Split.restore_todo vTodo]; rfl
  have lookPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep v lookStep
  let choose := {v with todo := .branch (.local "$shortCircuitLeft202") overflowCallArm .skip::branches}
  have skipPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep look (show step lexerS3 look = .next choose from rfl)
  let selected := {v with todo := .stmt overflowCallArm::branches}
  have leftRead : v.frame.read v.state "$shortCircuitLeft202" = .ok (.bool true) :=
    vAgree _ _ (by simp [Hoare.Symbolic.read,List.find?,Option.toExcept])
  have selectStep : step lexerS3 choose = .next selected := by
    simp [step,perform,choose,selected,evalBool,Validator.Showcase.FragmentV1.eval,Value.asBool,leftRead,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have selectPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep choose selectStep
  let arguments := {v with todo := .stmt overflowArgs::.stmt (.seq Scan.numberStatement overflowCopy)::branches}
  have argsPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep selected
    (show step lexerS3 selected = .next arguments from rfl)
  have argsRun : stableExec a v.state.mem (numberEnv begin cursor finish) overflowArgs =
      .ok (("$callArgument205",u64 cursor)::("$callArgument204",u64 begin)::numberEnv begin cursor finish,.normal) := by
    change Hoare.Symbolic.execControl _ _ _ _ _ _ = _
    number_cert
  obtain ⟨w,wPath,wLive,wSrc,wTodo,wAgree⟩ := finite_read_stage
    (c := arguments) (Split.live_todo vLive _) vSrc rfl vKnown argsRun
  have wKnown := read_path_inputs wPath vKnown number_env_kept
  let target := {w with todo := .stmt Scan.numberStatement::.stmt overflowCopy::branches}
  have lastStep : step lexerS3 w = .next target := by rw [←Split.restore_todo wTodo]; rfl
  have lastPath := CoreRules.ReadPath.todoStep lexerS3 a stableKeep w lastStep
  refine ⟨target,enterPath.trans (firstPath.trans (uPath.trans (secondPath.trans (vPath.trans
    (lookPath.trans (skipPath.trans (selectPath.trans (argsPath.trans (wPath.trans lastPath))))))))),
    Split.live_todo wLive _,wSrc,wKnown,?_,rfl⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact wAgree _ _ (by simp [Scan.numberSite,Hoare.Symbolic.read,List.find?,Option.toExcept])
  · exact wAgree _ _ (by simp [Scan.numberSite,Hoare.Symbolic.read,List.find?,Option.toExcept])

#print axioms number_overflow_head
end S6.ScanLine
