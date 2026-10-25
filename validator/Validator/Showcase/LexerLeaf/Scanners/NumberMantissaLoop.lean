import Validator.Showcase.LexerLeaf.Scanners.NumberFacts

/-!
[inferred] MantissaInv is preserved by every frozen mantissa path and reaches the first marker.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — first numeric loop invariant and termination.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false

 theorem mantissa_admit_shape (shape : NumberShape a m begin finish marker expStart)
    (hlo : begin ≤ pos) (hhi : pos ≤ marker) :
    mantissaAdmit a m finish pos = decide (pos < marker) := by
  by_cases more : pos < marker
  · have bytes := shape.before_marker pos hlo more
    simp [mantissaAdmit,more,bytes,show pos < finish from Nat.lt_trans more shape.marker_lt]
  · have eq : pos = marker := by omega
    subst pos
    rcases shape.marker_byte with he|he <;> simp [mantissaAdmit,he]

 theorem number_mantissa_loop (a : EntryInput) (snapshot : Mem) (begin finish marker expStart : Nat)
    (shape : NumberShape a snapshot begin finish marker expStart) (hf : finish ≤ a.n)
    (c : Config) (s : Mantissa) (inv : MantissaInv a snapshot begin finish marker c.frame c.state c.callers s) :
    ∃ t result, Checked lexerS3 a numberMantissaLoop c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect numberMantissaProtected c.frame c.state t.state ∧
      MantissaInv a snapshot begin finish marker t.frame t.state t.callers result ∧ result.pos = marker := by
  have hmarker : marker < finish := shape.marker_lt
  obtain ⟨flow,t,path,frame,effect,post⟩ := number_loop_rule a numberMantissaProtected
    numberMantissaPrep numberMantissaCond numberMantissaAnn numberMantissaBody
    (MantissaInv a snapshot begin finish marker) (fun s => decide (s.pos < marker)) (fun s => finish-s.pos)
    (fun _ _ _ _ => False)
    (fun c s h => number_mantissa_checks a snapshot begin finish marker c s h hf shape.marker_lt)
    rfl rfl (fun _ => rfl) (by
      intro d s hinv
      obtain ⟨facts,input,bounded,memory⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      obtain ⟨env,exec,cond,known⟩ := number_mantissa_prep a d.state.mem begin finish s hn (by have := bounded.2.1; omega) hf
      obtain ⟨t,path,frame,effect,agree,_⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      refine ⟨t,path,frame,effect,⟨facts.of_alloc frame (checked_callers path) effect,
        number_known_inputs agree known,bounded,effect.memory.trans memory⟩,?_⟩
      change (t.frame.read t.state "$shortCircuitResult15" >>= Value.asBool) = _
      rw [agree _ _ cond]
      simp only [Bind.bind,Except.bind,Value.asBool,memory,
        mantissa_admit_shape shape bounded.1 bounded.2.1]
      rfl
    ) (by
      intro d s hinv more
      obtain ⟨facts,input,bounded,memory⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      have less : s.pos < marker := by simpa only [decide_eq_true_eq] using more
      obtain ⟨env,flow,exec,known,hflow⟩ := number_mantissa_body a d.state.mem begin finish marker s hn hf shape.marker_lt bounded less
      obtain ⟨t,path,frame,effect,agree,stack⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      let next := mantissaStep s (byteAt a d.state.mem s.pos) (thresholdValue s.significant)
      refine ⟨flow,t,path,frame,effect,stack,Or.inr ⟨next,hflow,
        ⟨facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,
          mantissa_step_bounded bounded less,effect.memory.trans memory⟩,?_⟩⟩
      have advanced : next.pos = s.pos+1 := by unfold next mantissaStep; split <;> simp only; split <;> rfl
      change finish-next.pos < finish-s.pos
      rw [advanced]
      omega
    ) c s inv
  rcases post with ⟨rfl,result,hinv,stop⟩|⟨vs,rfl,hfalse⟩
  · refine ⟨t,result,path,frame,effect,hinv,?_⟩
    have bound := hinv.2.2.1.2.1
    have less : ¬ result.pos < marker := by simpa only [decide_eq_false_iff_not] using stop
    omega
  · contradiction

#print axioms number_mantissa_loop
end Validator.Showcase.FragmentV1.Lexer.Scanners
