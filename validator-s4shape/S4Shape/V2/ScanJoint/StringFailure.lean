import S4Shape.V2.ScanJoint.StringLiteralExec
import S4Shape.V2.ScanJoint.StringFrozenLiteralExec

-- @ref LLP 0002.003#115-for-ccheever — execute both refusal bodies with their literal pending-return tasks.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure RefusalPoint (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task) where
  frozen : Config
  variant : Config
  next : Nat
  path : PairedPath o f v frozen variant
  facts : Color.Facts o frozen variant next o.finish
  frozenRead : ReadEffect Color.keep f.frame f.state frozen.state
  variantRead : ReadEffect Color.keep v.frame v.state variant.state
  advance : pos < next
  bound : next ≤ o.finish
  frozenRun : Checked lexerS3 o.af ScanSplit.Quoted.quoteBody
    {f with todo := .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF}
    .returned [u32 4] frozen
  variantRun : Hoare.Checked shapeProgram o.av body
    {v with todo := .loopNext prep condition annotation body [o.finish-pos] :: tailV} .returned [u32 4] variant
  frozenLiteral : ∃ rest, frozen.todo = .stmt (.ret [.lit (u32 4)]) :: rest
  variantLiteral : ∃ rest, variant.todo = .stmt (.ret [.lit (u32 4)]) :: rest

def RefusalReturnSites : Prop :=
  ∀ (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task),
    Facts o f v pos → pos < o.finish → o.finish ≤ o.af.n →
    f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF →
    v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV →
    byteAt o.af f.state.mem pos = 92 →
    (pos+1 = o.finish ∨ ¬ AllowedEscape (byteAt o.af f.state.mem (pos+1))) →
    ∀ rp : RefusalPoint o f v pos tailF tailV,
      ∃ restF restV, rp.frozen.todo = .stmt (.ret [.lit (u32 4)]) :: restF ∧
        rp.variant.todo = .stmt (.ret [.lit (u32 4)]) :: restV

theorem refusal_point_of_runs (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task)
    (facts : Facts o f v pos) (advance : pos < next) (upper : next ≤ o.finish)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF)
    (todoV : v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV)
    (runF : Symbolic.execControl
      (Symbolic.controlReadAtom LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths o.af)
        (Symbolic.byteFetch "b" o.af.source (o.af.n+64) f.state.mem))
      LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths o.af)
      (ScanSplit.Quoted.quoteEnv pos o.finish) ScanSplit.Quoted.quoteBody = .ok (outF,.returned [u32 4]))
    (runV : Color.exec o.av v.state.mem (ScanSplit.Quoted.quoteEnv pos o.finish) body = .ok (outV,.returned [u32 4]))
    (cursorF : Symbolic.read outF "i@1393" = .ok (u64 next))
    (cursorV : Hoare.Symbolic.read outV "i@1393" = .ok (u64 next)) :
    Nonempty (RefusalPoint o f v pos tailF tailV) := by
  let nextF := .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF
  let nextV := .loopNext prep condition annotation body [o.finish-pos] :: tailV
  obtain ⟨t,checkedF,frameF,readF,agreeF,pendingF⟩ := Frozen.literal_read_exec lexerS3 o.af
    ScanSplit.Quoted.quoteBody {f with todo := nextF}
    facts.color.frozen.live.shape facts.color.frozen.live.distinct
    (Simple.agrees_of_inputs facts.frozenInputs)
    (Scan.source_lengths facts.color.frozen.source) (Scan.source_fetch facts.color.frozen.source)
    (body_returns_literal_four false) runF
  obtain ⟨u,checkedV,frameV,readV,agreeV,pendingV⟩ := literal_read_exec shapeProgram o.av body {v with todo := nextV}
    facts.color.variant.shape facts.color.variant.distinct (Simple.agrees_of_inputs facts.variantInputs)
    (IdentProof.v_source_lengths facts.color.variant.source) (IdentProof.v_source_fetch facts.color.variant.source)
    (body_returns_literal_four true) runV
  have pf := checked_path todoF checkedF frameF
  have pv := checked_path todoV checkedV frameV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ Color.keep :=
    List.mem_append_left _ (Scan.scan_readonly ▸ member)
  have effF := effect_of_read facts.color.frozen.live frameF pf.callers (ScanSplit.Quoted.read_restrict readF names)
  have effV := effect_of_read facts.color.variantLive frameV pv.callers
    (ScanSplit.Quoted.read_restrict readV (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have after_ := facts.color.after frameF frameV readF readV pf.callers pv.callers effV (agreeF _ _ cursorF) (agreeV _ _ cursorV)
  exact ⟨⟨t,u,next,paired_read pf pv effF effV,after_,readF,readV,advance,upper,checkedF,checkedV,pendingF,pendingV⟩⟩

theorem refusal_point (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task)
    (facts : Facts o f v pos) (inside : pos < o.finish) (bound : o.finish ≤ o.af.n)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF)
    (todoV : v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV)
    (slash : byteAt o.af f.state.mem pos = 92)
    (refusal : pos+1 = o.finish ∨ ¬ AllowedEscape (byteAt o.af f.state.mem (pos+1))) :
    Nonempty (RefusalPoint o f v pos tailF tailV) := by
  have hn : o.af.n ≤ 16777214 := facts.color.frozen.source.1.1.1
  have slashBits : f.state.mem (o.af.source+BitVec.ofNat 64 pos) = 92 := by apply BitVec.eq_of_toNat_eq; exact slash
  have bytes := facts.color.bytes pos (by omega)
  by_cases atEnd : pos+1 = o.finish
  · obtain ⟨outV,runV,cursorV⟩ := end_certificate o.av v.state.mem pos o.finish
      (by simpa only [o.same.2.2.2.2.1] using hn) inside (by simpa only [o.same.2.2.2.2.1] using bound)
      (by simpa only [←bytes] using slash) atEnd
    exact refusal_point_of_runs o f v pos tailF tailV facts (by omega) (by omega) todoF todoV
      (ScanSplit.Quoted.quote_case_End o.af f.state.mem pos o.finish inside bound hn slashBits atEnd) runV
      (ScanSplit.Quoted.quote_case_End_reads o.af f.state.mem pos o.finish).1 cursorV
  · have more : pos+1 < o.finish := by omega
    have invalid : ¬ AllowedEscape (byteAt o.af f.state.mem (pos+1)) := by rcases refusal with h | h; contradiction; exact h
    have bytes1 := facts.color.bytes (pos+1) (by omega)
    have excludes (n : Nat) (allowed : AllowedEscape n) : f.state.mem (o.af.source+BitVec.ofNat 64 (pos+1)) ≠ BitVec.ofNat 8 n := by
      intro eq
      apply invalid
      have eqNat : byteAt o.af f.state.mem (pos+1) = n := by
        have small : n < 256 := by rcases allowed with rfl | rfl | rfl | rfl | rfl | rfl <;> decide
        simp [byteAt,eq,Nat.mod_eq_of_lt small]
      exact eqNat ▸ allowed
    have runF := ScanSplit.Quoted.quote_case_Invalid o.af f.state.mem pos o.finish inside bound hn slashBits more
      (excludes 110 (Or.inl rfl)) (excludes 116 (Or.inr (Or.inl rfl)))
      (excludes 34 (Or.inr (Or.inr (Or.inl rfl)))) (excludes 92 (Or.inr (Or.inr (Or.inr (Or.inl rfl)))))
      (excludes 96 (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl rfl)))))) (excludes 36 (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr rfl))))))
    obtain ⟨outV,runV,cursorV⟩ := invalid_certificate o.av v.state.mem pos o.finish
      (by simpa only [o.same.2.2.2.2.1] using hn) more (by simpa only [o.same.2.2.2.2.1] using bound)
      (by simpa only [←bytes] using slash) (by simpa only [←bytes1] using invalid)
    exact refusal_point_of_runs o f v pos tailF tailV facts (by omega) (by omega) todoF todoV runF runV
      (ScanSplit.Quoted.quote_case_Invalid_reads o.af f.state.mem pos o.finish).1 cursorV

theorem refusal_return_sites : RefusalReturnSites := by
  intro o f v pos tailF tailV facts inside bound todoF todoV slash refusal rp
  obtain ⟨restF,pendingF⟩ := rp.frozenLiteral
  obtain ⟨restV,pendingV⟩ := rp.variantLiteral
  exact ⟨restF,restV,pendingF,pendingV⟩

theorem refusal_of_sites (sites : RefusalReturnSites) : RefusalBodyReplay := by
  intro o f v pos tailF tailV facts inside bound todoF todoV slash refusal
  obtain ⟨rp⟩ := refusal_point o f v pos tailF tailV facts inside bound todoF todoV slash refusal
  obtain ⟨restF,restV,pendingF,pendingV⟩ := sites o f v pos tailF tailV facts inside bound todoF todoV slash refusal rp
  exact ⟨⟨rp.frozen,rp.variant,rp.next,rp.path,rp.facts,rp.frozenRead,rp.variantRead,rp.advance,rp.bound,
    Or.inr (Or.inl ⟨restF,restV,pendingF,pendingV⟩)⟩⟩

#print axioms refusal_point
#print axioms refusal_return_sites
#print axioms refusal_of_sites
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
