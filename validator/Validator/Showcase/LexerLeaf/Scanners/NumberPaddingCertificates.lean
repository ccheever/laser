import Validator.Showcase.LexerLeaf.Scanners.NumberMantissaPrep
import Validator.Showcase.LexerLeaf.Scanners.NumberArithmetic

/-!
[inferred] Padding only increments significant or returns false, and calls the frozen threshold summary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — third numeric loop arithmetic and early return.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def finalNumberEnv (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat) : Env :=
  [("exponent@5850",i64 exponent),("order@6244",i64 order)] ++ mantissaEnv begin finish {s with significant := significant}

def numberPaddingProtected : List Name := numberProtected ++
  ["integer_digits@4947","zeros@4981","fraction@5038","comparison@5065","exponent@5850","order@6244"]

noncomputable def numberPaddingExec (a : EntryInput) (m : Mem) :=
  execControl (thresholdReadAtom LaserFragment.fn_938.locals numberPaddingProtected a m "$callArgument110" "$callResult111"
    ⟨"number.lsr",379,10,[]⟩) LaserFragment.fn_938.locals numberPaddingProtected (sourceLengths a)

 theorem number_padding_exec_sound (c : Config) (source : Source a c) (pool : Pool a c) (live : Live c)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_938.locals) (distinct : CellDistinct c.frame)
    (agree : Agrees c.frame c.state env)
    (run : numberPaddingExec a c.state.mem env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect numberPaddingProtected c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  threshold_read_exec_sound c shape distinct source pool agree live.bounds live.fresh live.rank live.ranks run

 theorem number_padding_prep (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat) :
    ∃ env, numberPaddingExec a m (finalNumberEnv begin finish s exponent order significant) numberPaddingPrep =
      .ok (env,.normal) ∧ NumberKnown env (finalNumberEnv begin finish s exponent order significant) ∧
      Symbolic.read env "$lhs108" = .ok (u64 significant) ∧ Symbolic.read env "$rhs109" = .ok (u64 309) := by
  refine ⟨_,rfl,?_,rfl,rfl⟩
  intro pair hp
  simp only [finalNumberEnv,mantissaEnv,List.cons_append,List.nil_append,List.append_nil,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl

macro "number_padding_cert" : tactic => `(tactic| (
  change execControl _ _ _ _ _ numberPaddingBody = _
  repeat' first
  | number_control_step
  | control_call_step
  | solve | simp (disch := omega) [*,finalNumberEnv,mantissaEnv,numberPaddingProtected,numberProtected,
      thresholdReadAtom,controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,
      Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
      Width.bits,u64,u8,i64,byteFetch,bits_beq,unsigned_eq,unsigned_lt,unsigned_add,
      Nat.mod_eq_of_lt,BitVec.ofNat_toNat,BitVec.setWidth_eq,← BitVec.ofNat_add]
      <;> (first | rfl | omega | constructor <;> rfl)))

macro "number_padding_known" : tactic => `(tactic| (
  intro pair hp
  simp only [finalNumberEnv,mantissaEnv,List.cons_append,List.nil_append,List.append_nil,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp [*,finalNumberEnv,mantissaEnv,Symbolic.read,List.find?,Option.toExcept,u64,i64,← BitVec.ofNat_add]))

 theorem number_padding_body_more (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat)
    (bound : significant < 309) (zero : thresholdValue significant = 48) :
    ∃ env, numberPaddingExec a m (finalNumberEnv begin finish s exponent order significant) numberPaddingBody =
      .ok (env,.normal) ∧ NumberKnown env (finalNumberEnv begin finish s exponent order (significant+1)) := by
  classical
  have hsafe := safe_size_add significant 1 (by omega)
  refine ⟨_,(by number_padding_cert),?_⟩
  number_padding_known

 theorem number_padding_body_stop (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat)
    (bound : significant < 309) (nonzero : thresholdValue significant ≠ 48) :
    ∃ env, numberPaddingExec a m (finalNumberEnv begin finish s exponent order significant) numberPaddingBody =
      .ok (env,.returned [.bool false]) ∧ NumberKnown env (finalNumberEnv begin finish s exponent order significant) := by
  classical
  refine ⟨_,(by number_padding_cert),?_⟩
  number_padding_known

#print axioms number_padding_body_more
#print axioms number_padding_body_stop
end Validator.Showcase.FragmentV1.Lexer.Scanners
