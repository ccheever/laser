import S6.ScanLine.ReadIR
import Validator.Showcase.LexerCore.ScanDecimal.Number

/-!
[inferred] Replay the frozen numeric prefix at its actual arm continuation,
retaining the stronger read-only effect and the source endpoint/flag pairing.
-- @ref LLP 0002.003.001#8-the-s6-pilot — numeric arm ingress through the overflow boundary.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem number_start_joint (_callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (pos finish : Nat)
    (src : Source a c) (live : LiveFrame scanLineFn c)
    (inputs : Inputs c (ScanDecimal.numberEnv pos pos finish))
    (header : CursorScope a s pos finish) (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : pos < finish) (bound : finish ≤ a.n) (digit : digitByte (byteAt a c.state.mem pos) = true) :
    ∃ (t : Config) (final : Scope),
      CoreRules.ReadPath lexerS3 a ScanDecimal.numberKeep {c with todo := .stmt ScanDecimal.arm::c.todo} t ∧
      t.todo = .stmt ScanDecimal.overflow::.stmt ScanDecimal.kind::c.todo ∧
      Prefix fullLayouts fullProgram numberPrefix s .normal final ∧
      CursorScope a final (numberEnd a c.state.mem pos finish) finish ∧ LocalEffect numberPrivate s final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      Inputs t [("i@1393",u64 (numberEnd a c.state.mem pos finish)),("begin@1610",u64 pos),("end@1289",u64 finish),
        ("exponent@2293",.bool (numberFlag a c.state.mem pos finish))] ∧
      machineRead final.context final.loans "exponent" = .ok (.bool (numberFlag a c.state.mem pos finish)) ∧
      pos < numberEnd a c.state.mem pos finish ∧ numberEnd a c.state.mem pos finish ≤ finish ∧
      (numberFlag a c.state.mem pos finish = true → NumberSlice a t.state.mem pos (numberEnd a c.state.mem pos finish)) := by
  let tailIR : Validator.Showcase.FragmentV1.Stmt := .seq (.seq ScanDecimal.exponent ScanDecimal.overflow) ScanDecimal.kind
  let mantleBase := {c with todo := .stmt tailIR::c.todo}
  have firstStep : step lexerS3 {c with todo := .stmt ScanDecimal.arm::c.todo} =
      .next {mantleBase with todo := .stmt ScanDecimal.mantissa::mantleBase.todo} := rfl
  have firstPath := CoreRules.ReadPath.todoStep lexerS3 a ScanDecimal.numberKeep _ firstStep
  obtain ⟨me,mrun,mi,mend,mbegin,mflag⟩ := ScanDecimal.mantissa_certificate a c.state.mem pos finish src.1.1.1 (by omega) bound
  obtain ⟨m,mchecked,mframe,meffect,magree,_⟩ := ScanDecimal.number_exec_sound a mantleBase ScanDecimal.mantissa _ me
    live.shape live.distinct src (agrees_of_inputs inputs) mrun
  have mpath := CoreRules.Checked.readPath mchecked mframe meffect
  have mtodo : m.todo = .stmt tailIR::c.todo := by cases mchecked.segment <;> assumption
  have mmem : m.state.mem = c.state.mem := meffect.1.2.1
  have markerBounds := ScanDecimal.fraction_bounds a c.state.mem (ScanDecimal.endpoint a c.state.mem pos finish) finish
    (ScanDecimal.endpoint_spec a c.state.mem pos finish (by omega)).2.1
  have mInputs : Inputs m (("exponent@2293",.bool false)::ScanDecimal.numberEnv pos (numberMarker a c.state.mem pos finish) finish) := by
    intro nv member
    simp only [ScanDecimal.numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact magree _ _ mflag
    · exact magree _ _ mi
    · exact magree _ _ mbegin
    · exact magree _ _ mend
  let paired := {m with todo := .stmt (.seq ScanDecimal.exponent ScanDecimal.overflow)::.stmt ScanDecimal.kind::c.todo}
  have splitPair : step lexerS3 m = .next paired := by rw [←Split.restore_todo mtodo]; rfl
  let exponentBase := {m with todo := .stmt ScanDecimal.overflow::.stmt ScanDecimal.kind::c.todo}
  have splitExponent : step lexerS3 paired = .next {exponentBase with todo := .stmt ScanDecimal.exponent::exponentBase.todo} := rfl
  have msrc := Scan.source_of_read src mframe meffect
  obtain ⟨ee,erun,ei,eend,ebegin,eflag⟩ := ScanDecimal.exponent_certificate a m.state.mem pos
    (numberMarker a c.state.mem pos finish) finish src.1.1.1 markerBounds.2 bound
  obtain ⟨t,echecked,eframe,eeffect,eagree,_⟩ := ScanDecimal.number_exec_sound a exponentBase ScanDecimal.exponent _ ee
    (by simpa only [exponentBase,mframe,mantleBase] using live.shape)
    (by simpa only [exponentBase,mframe,mantleBase,CellDistinct,CoreRules.CellDistinct] using live.distinct)
    msrc (agrees_of_inputs mInputs) erun
  have path : CoreRules.ReadPath lexerS3 a ScanDecimal.numberKeep {c with todo := .stmt ScanDecimal.arm::c.todo} t :=
    firstPath.trans (mpath.trans ((CoreRules.ReadPath.todoStep lexerS3 a ScanDecimal.numberKeep m splitPair).trans
      ((CoreRules.ReadPath.todoStep lexerS3 a ScanDecimal.numberKeep paired splitExponent).trans
        (CoreRules.Checked.readPath echecked eframe eeffect))))
  have ttodo : t.todo = .stmt ScanDecimal.overflow::.stmt ScanDecimal.kind::c.todo := by cases echecked.segment <;> assumption
  obtain ⟨final,sourcePath,sourceHeader,sourceEffect,sourceFlag⟩ := number_prefix_source header (by omega) bound
  have endEq : numberEnd a s.context.heap.mem pos finish = numberEnd a c.state.mem pos finish := by rw [shared.1]
  have flagEq : numberFlag a s.context.heap.mem pos finish = numberFlag a c.state.mem pos finish := by rw [shared.1]
  have wholeProgress := ScanDecimal.endpoint_progress a c.state.mem pos finish inside digit
  have wholeBounds := ScanDecimal.endpoint_spec a c.state.mem pos finish (by omega)
  have fracBounds := ScanDecimal.fraction_bounds a c.state.mem (ScanDecimal.endpoint a c.state.mem pos finish) finish wholeBounds.2.1
  have numberBounds := ScanDecimal.number_bounds a c.state.mem (numberMarker a c.state.mem pos finish) finish fracBounds.2
  have progress : pos < numberEnd a c.state.mem pos finish := by dsimp only [numberEnd,numberMarker] at *; omega
  have upper : numberEnd a c.state.mem pos finish ≤ finish := numberBounds.2
  refine ⟨t,final,path,ttodo,sourcePath,by simpa only [endEq] using sourceHeader,sourceEffect,?_,?_,
    by simpa only [flagEq] using sourceFlag,progress,upper,?_⟩
  · exact read_path_shared (c := {c with todo := .stmt ScanDecimal.arm::c.todo}) path (fun _ hm => List.mem_append_left _ hm)
      (sourceEffect.shared_scan (by simp [numberPrivate]) (by simp [numberPrivate]) shared)
  · intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · simpa only [mmem,numberEnd,numberMarker] using eagree _ _ ei
    · exact eagree _ _ ebegin
    · exact eagree _ _ eend
    · simpa only [mmem,numberFlag,numberMarker] using eagree _ _ eflag
  · intro accepted
    obtain ⟨_,_,_,_,_,_,effect⟩ := path
    rw [effect.1.2.1]
    exact ScanDecimal.scanned_number_slice a c.state.mem pos finish inside bound digit accepted

#print axioms number_start_joint
end S6.ScanLine
