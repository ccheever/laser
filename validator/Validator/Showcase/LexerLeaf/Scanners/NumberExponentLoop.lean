import Validator.Showcase.LexerLeaf.Scanners.NumberFacts
import Validator.Showcase.LexerLeaf.Scanners.NumberExponentCertificates

/-!
[inferred] ExponentInv proves saturation, digit subtraction, cursor bounds and rank decrease.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — second numeric loop invariant and termination.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def ExponentInv (a : EntryInput) (snapshot : Mem) (begin finish expStart : Nat) (s : Mantissa) (negative : Bool)
    (f : Frame) (st : State) (callers : List Caller) (x : Nat × Nat) : Prop :=
  NumericFrame a f st callers ∧ Inputs (numericConfig f st callers) (exponentEnv begin finish s x.1 x.2 negative) ∧
    expStart ≤ x.1 ∧ x.1 ≤ finish ∧ x.2 ≤ 655359 ∧ st.mem = snapshot

 theorem number_exponent_checks (a : EntryInput) (snapshot : Mem) (begin finish expStart : Nat) (s : Mantissa) (negative : Bool)
    (c : Config) (x : Nat × Nat) (hinv : ExponentInv a snapshot begin finish expStart s negative c.frame c.state c.callers x)
    (hf : finish ≤ a.n) :
    checkClauses c.frame c.state numberExponentAnn.invariants = .ok none ∧
    checkClauses c.frame c.state numberExponentAnn.rankChecks = .ok none ∧
    FragmentV1.eval c.frame c.state numberExponentAnn.rank = .ok (u64 (finish-x.1)) ∧ finish-x.1 < 2^64 := by
  obtain ⟨facts,input,hlo,hpos,hexp,memory⟩ := hinv
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  have hbound : finish ≤ a.n+64 := by omega
  have agree : Agrees c.frame c.state (exponentEnv begin finish s x.1 x.2 negative) := agrees_of_inputs input
  have lengths : ∀ n, Sound (sourceLengths a n) (FragmentV1.eval c.frame c.state (.len n)) := source_lengths facts.source
  refine ⟨clauses_sound agree lengths _ _ ?_,clauses_sound agree lengths _ _ ?_,eval_sound agree lengths _ _ ?_,by omega⟩
  · simp (disch := omega) [*,numberExponentAnn,exponentEnv,mantissaEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
      List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      u64,Width.bits,Nat.mod_eq_of_lt]
  · simp (disch := omega) [*,numberExponentAnn,exponentEnv,mantissaEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
      List.find?,safe_size_sub,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,Width.bits]
  · simp (disch := omega) [*,numberExponentAnn,exponentEnv,mantissaEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_sub,
      ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
    exact ofNat64_sub finish x.1 (by omega) hpos

 theorem number_exponent_loop (a : EntryInput) (snapshot : Mem) (begin finish marker expStart : Nat)
    (shape : NumberShape a snapshot begin finish marker expStart) (hf : finish ≤ a.n) (s : Mantissa) (negative : Bool)
    (c : Config) (pos exponent : Nat)
    (inv : ExponentInv a snapshot begin finish expStart s negative c.frame c.state c.callers (pos,exponent)) :
    ∃ t result, Checked lexerS3 a numberExponentLoop c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect numberExponentProtected c.frame c.state t.state ∧
      ExponentInv a snapshot begin finish expStart s negative t.frame t.state t.callers (finish,result) := by
  obtain ⟨flow,t,path,frame,effect,post⟩ := number_loop_rule a numberExponentProtected
    numberExponentPrep numberExponentCond numberExponentAnn numberExponentBody
    (ExponentInv a snapshot begin finish expStart s negative) (fun x => decide (x.1 < finish)) (fun x => finish-x.1)
    (fun _ _ _ _ => False)
    (fun c x h => number_exponent_checks a snapshot begin finish expStart s negative c x h hf)
    rfl rfl (fun _ => rfl) (by
      intro d x hinv
      obtain ⟨facts,input,hlo,hpos,hexp,memory⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      obtain ⟨env,exec,known,lhs,rhs⟩ := number_exponent_prep a d.state.mem begin finish x.1 x.2 s negative
      obtain ⟨t,path,frame,effect,agree,_⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      refine ⟨t,path,frame,effect,⟨facts.of_alloc frame (checked_callers path) effect,
        number_known_inputs agree known,hlo,hpos,hexp,effect.memory.trans memory⟩,?_⟩
      unfold evalBool
      simp only [numberExponentCond,FragmentV1.eval,agree _ _ lhs,agree _ _ rhs,Bind.bind,Except.bind]
      simp (disch := omega) [unsigned_lt,u64,Value.asBool,Nat.mod_eq_of_lt,BitVec.toNat_ofNat,Width.bits,Pure.pure,Except.pure]
    ) (by
      intro d x hinv more
      obtain ⟨facts,input,hlo,hpos,hexp,memory⟩ := hinv
      have hn : a.n ≤ 16777214 := facts.source.1.1.1
      have less : x.1 < finish := by simpa only [decide_eq_true_eq] using more
      have digit : digitByte (byteAt a d.state.mem x.1) = true := by rw [memory]; exact shape.exponent x.1 hlo less
      obtain ⟨env,exec,known⟩ := number_exponent_body a d.state.mem begin finish x.1 x.2 s negative hn hf less hexp digit
      obtain ⟨t,path,frame,effect,agree,stack⟩ := number_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      have digitBound := decimal_digit_bounds digit
      refine ⟨.normal,t,path,frame,effect,stack,Or.inr ⟨(x.1+1,exponentStep x.2 (byteAt a d.state.mem x.1)),Or.inl rfl,
        ⟨facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,by omega,by omega,
          exponent_step_bound x.2 hexp _ digitBound.1 digitBound.2,effect.memory.trans memory⟩,by dsimp; omega⟩⟩
    ) c (pos,exponent) inv
  rcases post with ⟨rfl,result,hinv,stop⟩|⟨vs,rfl,hfalse⟩
  · have hpos : result.1 = finish := by have hb := hinv.2.2.2.1; simp only [decide_eq_false_iff_not] at stop; omega
    rcases result with ⟨rp,re⟩
    dsimp only at hpos
    subst rp
    exact ⟨t,re,path,frame,effect,hinv⟩
  · contradiction

#print axioms number_exponent_loop
end Validator.Showcase.FragmentV1.Lexer.Scanners
