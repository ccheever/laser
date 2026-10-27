import S6.Helpers.NumberTrace

-- @ref LLP 0002.003.001#8-the-s6-pilot — augment the generic IR loop invariant with its exact mantissa history.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem mantissa_loop_history (a : EntryInput) (snapshot : Mem) (begin finish marker expStart : Nat)
    (shape : NumberShape a snapshot begin finish marker expStart) (hf : finish ≤ a.n)
    (c : Config) (s : Mantissa) (inv : MantissaInv a snapshot begin finish marker c.frame c.state c.callers s) :
    ∃ t result, Checked lexerS3 a numberMantissaLoop c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect numberMantissaProtected c.frame c.state t.state ∧
      MantissaInv a snapshot begin finish marker t.frame t.state t.callers result ∧ result.pos = marker ∧
      MantissaTrace a snapshot marker s result := by
  have hmarker : marker < finish := shape.marker_lt
  obtain ⟨flow,t,path,frame,effect,post⟩ := number_loop_rule a numberMantissaProtected
    numberMantissaPrep numberMantissaCond numberMantissaAnn numberMantissaBody
    (fun f st callers x => MantissaInv a snapshot begin finish marker f st callers x ∧ MantissaTrace a snapshot marker s x) (fun s => decide (s.pos < marker)) (fun s => finish-s.pos)
    (fun _ _ _ _ => False)
    (fun c s h => number_mantissa_checks a snapshot begin finish marker c s h.1 hf shape.marker_lt)
    rfl rfl (fun _ => rfl) (by
      intro d s hinv
      obtain ⟨⟨facts,input,bounded,memory⟩,history⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      obtain ⟨env,exec,cond,known⟩ := number_mantissa_prep a d.state.mem begin finish s hn (by have := bounded.2.1; omega) hf
      obtain ⟨t,path,frame,effect,agree,_⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      refine ⟨t,path,frame,effect,⟨⟨facts.of_alloc frame (checked_callers path) effect,
        number_known_inputs agree known,bounded,effect.memory.trans memory⟩,history⟩,?_⟩
      change (t.frame.read t.state "$shortCircuitResult15" >>= Value.asBool) = _
      rw [agree _ _ cond]
      simp only [Bind.bind,Except.bind,Value.asBool,memory,
        mantissa_admit_shape shape bounded.1 bounded.2.1]
      rfl
    ) (by
      intro d s hinv more
      obtain ⟨⟨facts,input,bounded,memory⟩,history⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      have less : s.pos < marker := by simpa only [decide_eq_true_eq] using more
      obtain ⟨env,flow,exec,known,hflow⟩ := number_mantissa_body a d.state.mem begin finish marker s hn hf shape.marker_lt bounded less
      obtain ⟨t,path,frame,effect,agree,stack⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      let next := mantissaStep s (byteAt a d.state.mem s.pos) (thresholdValue s.significant)
      refine ⟨flow,t,path,frame,effect,stack,Or.inr ⟨next,hflow,
        ⟨⟨facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,
          mantissa_step_bounded bounded less,effect.memory.trans memory⟩,by simpa only [next,memory] using ModelTrace.snoc history less⟩,?_⟩⟩
      have advanced : next.pos = s.pos+1 := by unfold next mantissaStep; split <;> simp only; split <;> rfl
      change finish-next.pos < finish-s.pos
      rw [advanced]
      omega
    ) c s ⟨inv,.refl⟩
  rcases post with ⟨rfl,result,hinv,stop⟩|⟨vs,rfl,hfalse⟩
  · refine ⟨t,result,path,frame,effect,hinv.1,?_,hinv.2⟩
    have bound := hinv.1.2.2.1.2.1
    have less : ¬ result.pos < marker := by simpa only [decide_eq_false_iff_not] using stop
    omega
  · contradiction

#print axioms mantissa_loop_history
end S6.Pilot.NumberJoint
