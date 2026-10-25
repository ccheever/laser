import Validator.Showcase.LexerLeaf.Scanners.NumberMantissaBody
import Validator.Showcase.LexerLeaf.Scanners.NumberLoopRule
import Validator.Showcase.LexerLeaf.Scanners.NumberShape

/-!
[inferred] Numeric loop invariants carry live cells, source/pool descriptors and exact locals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric loop resource invariants.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config} {readonly : List Name}

def numericConfig (f : Frame) (s : State) (callers : List Caller) : Config := ⟨s,f,[],callers⟩

structure NumericFrame (a : EntryInput) (f : Frame) (s : State) (callers : List Caller) : Prop where
  source : Source a (numericConfig f s callers)
  pool : Pool a (numericConfig f s callers)
  live : Live (numericConfig f s callers)
  shape : f.bindings.map (·.decl) = LaserFragment.fn_938.locals
  distinct : CellDistinct f

 theorem NumericFrame.of_alloc (h : NumericFrame a c.frame c.state c.callers)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : AllocReadEffect readonly c.frame c.state t.state) : NumericFrame a t.frame t.state t.callers := by
  refine ⟨source_of_alloc (c := c) (t := t) h.source frame effect,
    pool_of_alloc (c := c) (t := t) h.pool frame effect,
    Live.of_alloc (c := c) (t := t) h.live frame callers effect,?_,?_⟩
  · simpa only [frame] using h.shape
  · simpa only [frame] using h.distinct

def MantissaInv (a : EntryInput) (snapshot : Mem) (begin finish marker : Nat)
    (f : Frame) (st : State) (callers : List Caller) (s : Mantissa) : Prop :=
  NumericFrame a f st callers ∧ Inputs (numericConfig f st callers) (mantissaEnv begin finish s) ∧
    s.Bounded begin marker ∧ st.mem = snapshot

 theorem number_mantissa_checks (a : EntryInput) (snapshot : Mem) (begin finish marker : Nat)
    (c : Config) (s : Mantissa) (hinv : MantissaInv a snapshot begin finish marker c.frame c.state c.callers s)
    (hf : finish ≤ a.n) (hm : marker < finish) :
    checkClauses c.frame c.state numberMantissaAnn.invariants = .ok none ∧
    checkClauses c.frame c.state numberMantissaAnn.rankChecks = .ok none ∧
    FragmentV1.eval c.frame c.state numberMantissaAnn.rank = .ok (u64 (finish-s.pos)) ∧ finish-s.pos < 2^64 := by
  obtain ⟨facts,input,bounded,memory⟩ := hinv
  rcases bounded with ⟨hbegin,hpos,hdigits,hzeros,hsig,hcmpLo,hcmpHi⟩
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  have hposFinish : s.pos ≤ finish := by omega
  have hbound : finish ≤ a.n+64 := by omega
  have agree : Agrees c.frame c.state (mantissaEnv begin finish s) := agrees_of_inputs input
  have lengths : ∀ n, Sound (sourceLengths a n) (FragmentV1.eval c.frame c.state (.len n)) := source_lengths facts.source
  refine ⟨clauses_sound agree lengths _ _ ?_,clauses_sound agree lengths _ _ ?_,eval_sound agree lengths _ _ ?_,by omega⟩
  · simp (disch := omega) [*,numberMantissaAnn,mantissaEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
      List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      u64,Width.bits,Nat.mod_eq_of_lt]
  · simp (disch := omega) [*,numberMantissaAnn,mantissaEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
      List.find?,safe_size_sub,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,Width.bits]
  · simp (disch := omega) [*,numberMantissaAnn,mantissaEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_sub,
      ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
    exact ofNat64_sub finish s.pos (by omega) (by omega)

#print axioms number_mantissa_checks
end Validator.Showcase.FragmentV1.Lexer.Scanners
