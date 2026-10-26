import S4Shape.V2.ScanJoint.StringCloseCode
import S4Shape.V2.ScanJoint.CheckedPath

-- @ref LLP 0002.003#118-s4-the-route — closing quotes execute both body breaks and invariant checks in one replay.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem close_iteration (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task)
    (facts : Facts o f v pos) (inside : pos < o.finish) (bound : o.finish ≤ o.af.n)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF)
    (todoV : v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV)
    (quote : byteAt o.af f.state.mem pos = 34) : Nonempty (Iteration o f v pos tailF tailV) := by
  have hn : o.af.n ≤ 16777214 := facts.color.frozen.source.1.1.1
  have quoteBits : f.state.mem (o.af.source+BitVec.ofNat 64 pos) = 34 := by apply BitVec.eq_of_toNat_eq; exact quote
  have bytes := facts.color.bytes pos (by omega)
  let nextF := .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF
  let nextV := .loopNext prep condition annotation body [o.finish-pos] :: tailV
  let baseF := {f with todo := nextF}
  let baseV := {v with todo := nextV}
  have runF := ScanSplit.Quoted.quote_case_Close o.af f.state.mem pos o.finish inside bound hn quoteBits
  have readsF := ScanSplit.Quoted.quote_case_Close_reads o.af f.state.mem pos o.finish
  obtain ⟨outV,runV,cursorV,closedV⟩ := close_certificate o.av v.state.mem pos o.finish
    (by simpa only [o.same.2.2.2.2.1] using hn) inside (by simpa only [o.same.2.2.2.2.1] using bound)
    (by simpa only [←bytes] using quote)
  obtain ⟨t,checkedF,frameF,readF,agreeF,stackF⟩ := ScanSplit.Quoted.quote_exec
    (c := baseF) (facts.quoteFrame.todo _) facts.frozenInputs runF
  obtain ⟨u,checkedV,frameV,readV,agreeV,stackV⟩ := Hoare.Symbolic.execControlRead_sound shapeProgram o.av body baseV
    facts.color.variant.shape facts.color.variant.distinct (Simple.agrees_of_inputs facts.variantInputs)
    (IdentProof.v_source_lengths facts.color.variant.source) (IdentProof.v_source_fetch facts.color.variant.source) runV
  have pf := checked_path todoF checkedF frameF
  have pv := checked_path todoV checkedV frameV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ Color.keep :=
    List.mem_append_left _ (Scan.scan_readonly ▸ member)
  have effF := effect_of_read facts.color.frozen.live frameF pf.callers (ScanSplit.Quoted.read_restrict readF names)
  have effV := effect_of_read facts.color.variantLive frameV pv.callers
    (ScanSplit.Quoted.read_restrict readV (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have after_ := facts.color.after frameF frameV readF readV pf.callers pv.callers effV
    (agreeF _ _ readsF.1) (agreeV _ _ cursorV)
  obtain ⟨remainingF,pendingF⟩ : ∃ remaining, t.todo = .stmt .breakLoop :: remaining := by
    cases checkedF.segment <;> exact ⟨_,by assumption⟩
  obtain ⟨remainingV,pendingV⟩ : ∃ remaining, u.todo = .stmt .breakLoop :: remaining := by
    cases checkedV.segment <;> exact ⟨_,by assumption⟩
  have nearestF : loopExit false remainingF = .ok (.loopBreak ScanSplit.Quoted.quoteAnnotation :: tailF) := by
    simpa only [pendingF,baseF,nextF,loopExit,Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure] using stackF false
  have nearestV : loopExit false remainingV = .ok (.loopBreak annotation :: tailV) := by
    simpa only [pendingV,baseV,nextV,loopExit,Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure] using stackV false
  have checksF := ScanSplit.Quoted.quote_checks after_.frozen.source (pos+1) o.finish (by omega) bound after_.frozen.inputs
  have checksV := target_checks after_.variant (by omega) (by simpa only [o.same.2.2.2.2.1] using bound)
  have leaveF := break_path (p := lexerS3) (a := o.af) pendingF nearestF checksF.1
  have leaveV := break_path (p := shapeProgram) (a := o.av) pendingV nearestV checksV.1
  have leave : PairedPath o t u {t with todo := tailF} {u with todo := tailV} :=
    ⟨leaveF,leaveV,[],.refl _,.refl _⟩
  exact ⟨⟨_,_,pos+1,(paired_read pf pv effF effV).trans leave,after_.with_todo _ _,readF,readV,
    by omega,by omega,Or.inr (Or.inr ⟨true,agreeF _ _ readsF.2,agreeV _ _ closedV,rfl,rfl⟩)⟩⟩

#print axioms close_iteration
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
