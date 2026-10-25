import Validator.Showcase.LexerLeaf.Scanners.NumberFacts
import Validator.Showcase.LexerLeaf.Scanners.NumberPaddingCertificates

/-!
[inferred] PaddingInv bounds every significant count and preserves all signed counters.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — third numeric loop invariant and termination.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def PaddingInv (a : EntryInput) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (first : Nat)
    (f : Frame) (st : State) (callers : List Caller) (significant : Nat) : Prop :=
  NumericFrame a f st callers ∧ Inputs (numericConfig f st callers) (finalNumberEnv begin finish s exponent order significant) ∧
    first ≤ significant ∧ significant ≤ 309

def PaddingReturn (a : EntryInput) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (first : Nat)
    (vs : List Value) (f : Frame) (st : State) (callers : List Caller) : Prop :=
  vs = [.bool false] ∧ ∃ significant, PaddingInv a begin finish s exponent order first f st callers significant

 theorem number_padding_checks (a : EntryInput) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (first : Nat)
    (c : Config) (significant : Nat) (hinv : PaddingInv a begin finish s exponent order first c.frame c.state c.callers significant) :
    checkClauses c.frame c.state numberPaddingAnn.invariants = .ok none ∧
    checkClauses c.frame c.state numberPaddingAnn.rankChecks = .ok none ∧
    FragmentV1.eval c.frame c.state numberPaddingAnn.rank = .ok (u64 (309-significant)) ∧ 309-significant < 2^64 := by
  obtain ⟨facts,input,hlo,hhi⟩ := hinv
  have agree : Agrees c.frame c.state (finalNumberEnv begin finish s exponent order significant) := agrees_of_inputs input
  have lengths : ∀ n, Sound (sourceLengths a n) (FragmentV1.eval c.frame c.state (.len n)) := source_lengths facts.source
  refine ⟨clauses_sound agree lengths _ _ ?_,clauses_sound agree lengths _ _ ?_,eval_sound agree lengths _ _ ?_,by omega⟩
  · simp (disch := omega) [*,numberPaddingAnn,finalNumberEnv,mantissaEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
      List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      u64,Width.bits,Nat.mod_eq_of_lt]
  · simp (disch := omega) [*,numberPaddingAnn,finalNumberEnv,mantissaEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
      List.find?,safe_size_sub,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,Width.bits]
  · simp (disch := omega) [*,numberPaddingAnn,finalNumberEnv,mantissaEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_sub,
      ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
    exact ofNat64_sub 309 significant (by decide) hhi

 theorem number_padding_loop (a : EntryInput) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (first : Nat)
    (c : Config) (significant : Nat)
    (inv : PaddingInv a begin finish s exponent order first c.frame c.state c.callers significant) :
    ∃ (flow : Flow) (t : Config), Checked lexerS3 a numberPaddingLoop c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect numberPaddingProtected c.frame c.state t.state ∧
      ((flow = .normal ∧ PaddingInv a begin finish s exponent order first t.frame t.state t.callers 309) ∨
        ∃ vs, flow = .returned vs ∧ PaddingReturn a begin finish s exponent order first vs t.frame t.state t.callers) := by
  obtain ⟨flow,t,path,frame,effect,post⟩ := number_loop_rule a numberPaddingProtected
    numberPaddingPrep numberPaddingCond numberPaddingAnn numberPaddingBody
    (PaddingInv a begin finish s exponent order first) (fun n => decide (n < 309)) (fun n => 309-n)
    (PaddingReturn a begin finish s exponent order first)
    (fun c x h => number_padding_checks a begin finish s exponent order first c x h)
    rfl rfl (fun _ => rfl) (by
      intro d x hinv
      obtain ⟨facts,input,hlo,hhi⟩ := hinv
      obtain ⟨env,exec,known,lhs,rhs⟩ := number_padding_prep a d.state.mem begin finish s exponent order x
      obtain ⟨t,path,frame,effect,agree,_⟩ := number_padding_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
        (agrees_of_inputs input) exec
      refine ⟨t,path,frame,effect,⟨facts.of_alloc frame (checked_callers path) effect,
        number_known_inputs agree known,hlo,hhi⟩,?_⟩
      unfold evalBool
      simp only [numberPaddingCond,FragmentV1.eval,agree _ _ lhs,agree _ _ rhs,Bind.bind,Except.bind]
      simp (disch := omega) [unsigned_lt,u64,Value.asBool,Nat.mod_eq_of_lt,BitVec.toNat_ofNat,Width.bits,Pure.pure,Except.pure]
    ) (by
      intro d x hinv more
      obtain ⟨facts,input,hlo,hhi⟩ := hinv
      have less : x < 309 := by simpa only [decide_eq_true_eq] using more
      by_cases zero : thresholdValue x = 48
      · obtain ⟨env,exec,known⟩ := number_padding_body_more a d.state.mem begin finish s exponent order x less zero
        obtain ⟨t,path,frame,effect,agree,stack⟩ := number_padding_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
          (agrees_of_inputs input) exec
        exact ⟨.normal,t,path,frame,effect,stack,Or.inr ⟨x+1,Or.inl rfl,
          ⟨facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,by omega,by omega⟩,by omega⟩⟩
      · obtain ⟨env,exec,known⟩ := number_padding_body_stop a d.state.mem begin finish s exponent order x less zero
        obtain ⟨t,path,frame,effect,agree,stack⟩ := number_padding_exec_sound d facts.source facts.pool facts.live facts.shape facts.distinct
          (agrees_of_inputs input) exec
        exact ⟨.returned [.bool false],t,path,frame,effect,stack,Or.inl ⟨[.bool false],rfl,
          rfl,x,facts.of_alloc frame (checked_callers path) effect,number_known_inputs agree known,hlo,hhi⟩⟩
    ) c significant inv
  refine ⟨flow,t,path,frame,effect,?_⟩
  rcases post with ⟨rfl,result,hinv,stop⟩|returned
  · left
    have hsig : result = 309 := by have hb := hinv.2.2.2; simp only [decide_eq_false_iff_not] at stop; omega
    subst result
    exact ⟨rfl,hinv⟩
  · exact Or.inr returned

#print axioms number_padding_loop
end Validator.Showcase.FragmentV1.Lexer.Scanners
