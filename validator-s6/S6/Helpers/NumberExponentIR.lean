import S6.Helpers.NumberTrace

-- @ref LLP 0002.003.001#8-the-s6-pilot — augment the generic IR loop invariant with its exact mantissa history.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem exponent_loop_history (a : EntryInput) (snapshot : Mem) (begin finish marker expStart : Nat)
    (shape : NumberShape a snapshot begin finish marker expStart) (hf : finish ≤ a.n) (s : Mantissa) (negative : Bool)
    (c : Config) (pos exponent : Nat)
    (inv : ExponentInv a snapshot begin finish expStart s negative c.frame c.state c.callers (pos,exponent)) :
    ∃ t result, Checked lexerS3 a numberExponentLoop c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect numberExponentProtected c.frame c.state t.state ∧
      ExponentInv a snapshot begin finish expStart s negative t.frame t.state t.callers (finish,result) ∧
      ExponentTrace a snapshot finish (pos,exponent) (finish,result) := by
  obtain ⟨flow,t,path,frame,effect,post⟩ := number_loop_rule a numberExponentProtected
    numberExponentPrep numberExponentCond numberExponentAnn numberExponentBody
    (fun f st callers x => ExponentInv a snapshot begin finish expStart s negative f st callers x ∧ ExponentTrace a snapshot finish (pos,exponent) x) (fun x => decide (x.1 < finish)) (fun x => finish-x.1)
    (fun _ _ _ _ => False)
    (fun c x h => number_exponent_checks a snapshot begin finish expStart s negative c x h.1 hf)
    rfl rfl (fun _ => rfl) (by
      intro d x hinv
      obtain ⟨⟨facts,input,hlo,hpos,hexp,memory⟩,history⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      obtain ⟨env,exec,known,lhs,rhs⟩ := number_exponent_prep a d.state.mem begin finish x.1 x.2 s negative
      obtain ⟨t,path,frame,effect,agree,_⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      refine ⟨t,path,frame,effect,⟨⟨facts.of_alloc frame (checked_callers path) effect,
        number_known_inputs agree known,hlo,hpos,hexp,effect.memory.trans memory⟩,history⟩,?_⟩
      unfold evalBool
      simp only [numberExponentCond,Validator.Showcase.FragmentV1.eval,agree _ _ lhs,agree _ _ rhs,Bind.bind,Except.bind]
      simp (disch := omega) [unsigned_lt,u64,Value.asBool,Nat.mod_eq_of_lt,BitVec.toNat_ofNat,Width.bits,Pure.pure,Except.pure]
    ) (by
      intro d x hinv more
      obtain ⟨⟨facts,input,hlo,hpos,hexp,memory⟩,history⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      have less : x.1 < finish := by simpa only [decide_eq_true_eq] using more
      have digit : digitByte (byteAt a d.state.mem x.1) = true := by rw [memory]; exact shape.exponent x.1 hlo less
      obtain ⟨env,exec,known⟩ := number_exponent_body a d.state.mem begin finish x.1 x.2 s negative hn hf less hexp digit
      obtain ⟨t,path,frame,effect,agree,stack⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      have digitBound := decimal_digit_bounds digit
      refine ⟨.normal,t,path,frame,effect,stack,Or.inr ⟨(x.1+1,exponentStep x.2 (byteAt a d.state.mem x.1)),Or.inl rfl,
        ⟨⟨facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,by omega,by omega,
          exponent_step_bound x.2 hexp _ digitBound.1 digitBound.2,effect.memory.trans memory⟩,by simpa only [memory] using ModelTrace.snoc history less⟩,by dsimp; omega⟩⟩
    ) c (pos,exponent) ⟨inv,.refl⟩
  rcases post with ⟨rfl,result,hinv,stop⟩|⟨vs,rfl,hfalse⟩
  · have hpos : result.1 = finish := by have hb := hinv.1.2.2.2.1; simp only [decide_eq_false_iff_not] at stop; omega
    rcases result with ⟨rp,re⟩
    dsimp only at hpos
    subst rp
    exact ⟨t,re,path,frame,effect,hinv⟩
  · contradiction

#print axioms exponent_loop_history
end S6.Pilot.NumberJoint
