import S6.Helpers.NumberTrace

-- @ref LLP 0002.003.001#8-the-s6-pilot — every admitted padding loop returns false before the nonzero final threshold digit.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem threshold_last : thresholdValue 308 ≠ 48 := by cbv

theorem padding_returns_false (a : EntryInput) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (first : Nat)
    (c : Config) (significant : Nat)
    (inv : PaddingInv a begin finish s exponent order first c.frame c.state c.callers significant) (less : significant < 309) :
    ∃ t, Checked lexerS3 a numberPaddingLoop c .returned [.bool false] t ∧ t.frame = c.frame ∧
      AllocReadEffect numberPaddingProtected c.frame c.state t.state ∧
      ∃ result, PaddingInv a begin finish s exponent order first t.frame t.state t.callers result := by

  obtain ⟨flow,t,path,frame,effect,post⟩ := number_loop_rule a numberPaddingProtected
    numberPaddingPrep numberPaddingCond numberPaddingAnn numberPaddingBody
    (fun f st callers n => PaddingInv a begin finish s exponent order first f st callers n ∧ n ≤ 308) (fun n => decide (n < 309)) (fun n => 309-n)
    (PaddingReturn a begin finish s exponent order first)
    (fun c x h => number_padding_checks a begin finish s exponent order first c x h.1)
    rfl rfl (fun _ => rfl) (by
      intro d x hinv
      obtain ⟨⟨facts,input,hlo,hhi⟩,lastBound⟩ := hinv
      obtain ⟨env,exec,known,lhs,rhs⟩ := number_padding_prep a d.state.mem begin finish s exponent order x
      obtain ⟨t,path,frame,effect,agree,_⟩ := number_padding_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      refine ⟨t,path,frame,effect,⟨⟨facts.of_alloc frame (checked_callers path) effect,
        number_known_inputs agree known,hlo,hhi⟩,lastBound⟩,?_⟩
      unfold evalBool
      simp only [numberPaddingCond,Validator.Showcase.FragmentV1.eval,agree _ _ lhs,agree _ _ rhs,Bind.bind,Except.bind]
      simp (disch := omega) [unsigned_lt,u64,Value.asBool,Nat.mod_eq_of_lt,BitVec.toNat_ofNat,Width.bits,Pure.pure,Except.pure]
    ) (by
      intro d x hinv more
      obtain ⟨⟨facts,input,hlo,hhi⟩,lastBound⟩ := hinv
      have less : x < 309 := by simpa only [decide_eq_true_eq] using more
      by_cases zero : thresholdValue x = 48
      · have beforeLast : x < 308 := by
          have last : thresholdValue 308 ≠ 48 := threshold_last
          by_cases yes : x < 308
          · exact yes
          · have same : x = 308 := by omega
            exact False.elim (last (same ▸ zero))
        obtain ⟨env,exec,known⟩ := number_padding_body_more a d.state.mem begin finish s exponent order x less zero
        obtain ⟨t,path,frame,effect,agree,stack⟩ := number_padding_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
          (agrees_of_inputs input) exec
        exact ⟨.normal,t,path,frame,effect,stack,Or.inr ⟨x+1,Or.inl rfl,
          ⟨⟨facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,by omega,by omega⟩,by omega⟩,by omega⟩⟩
      · obtain ⟨env,exec,known⟩ := number_padding_body_stop a d.state.mem begin finish s exponent order x less zero
        obtain ⟨t,path,frame,effect,agree,stack⟩ := number_padding_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
          (agrees_of_inputs input) exec
        exact ⟨.returned [.bool false],t,path,frame,effect,stack,Or.inl ⟨[.bool false],rfl,
          rfl,x,facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,hlo,hhi⟩⟩
    ) c significant ⟨inv,by omega⟩
  rcases post with ⟨rfl,result,hinv,stop⟩ | ⟨vs,rfl,rfl,result,hinv⟩
  · have bound := hinv.2
    have stop' : ¬result < 309 := by simpa only [decide_eq_false_iff_not] using stop
    omega
  · exact ⟨t,path,frame,effect,result,hinv⟩

#print axioms padding_returns_false
end S6.Pilot.NumberJoint
