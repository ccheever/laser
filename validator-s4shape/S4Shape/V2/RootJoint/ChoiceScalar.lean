import S4Shape.V2.RootJoint.FallbackPair
import Validator.Showcase.LexerCore.RootSnapshot.NewlineSyntax
import Validator.Showcase.LexerCore.RootSnapshot.Scalar

/-! [observed] The manual update is selected exactly before refusals with a previous token.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — real short-circuit selection without successful-guard assumptions.
-/
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration.ChoiceScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def choiceFlag (refs count : Nat) : Bool := decide (refs = 0 ∧ 0 < count)
def choiceEnv (refs count : Nat) : Symbolic.Env := [("s@5117.nref",u64 refs),("s@5117.ntok",u64 count)]
def choiceBase (refs count : Nat) : Symbolic.Env :=
  [("$shortCircuitResult128",.bool (decide (refs=0))),("$shortCircuitLeft127",.bool (decide (refs=0))),
   ("$equalityRight126",u64 0),("$equalityLeft125",u64 refs)]++choiceEnv refs count
def choiceAfter (refs count : Nat) : Symbolic.Env :=
  if refs = 0 then [("$shortCircuitResult128",.bool (decide (0<count))),("$rhs130",u64 0),("$lhs129",u64 count)]++choiceBase refs count
  else choiceBase refs count

theorem choice_exec (refs count : Nat) (refsBound : refs < 2^64) (countBound : count < 2^64) :
    Symbolic.exec LaserFragment.fn_935.locals keep noLengths (choiceEnv refs count) Snapshot.choicePrep =
      .ok (choiceAfter refs count,none) := by
  change Symbolic.exec _ _ _ _ (.seq (.seq (.assign "$equalityLeft125" (.local "s@5117.nref"))
    (.assign "$equalityRight126" (.lit (u64 0))))
    (.seq (.assign "$shortCircuitLeft127" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft125") (.local "$equalityRight126"))))
    (.seq (.assign "$shortCircuitResult128" (.local "$shortCircuitLeft127"))
    (.ite .skip (.local "$shortCircuitLeft127") (.seq (.assign "$lhs129" (.local "s@5117.ntok"))
    (.seq (.assign "$rhs130" (.lit (u64 0))) (.assign "$shortCircuitResult128" (.binary .gt .unsigned (.local "$lhs129") (.local "$rhs130"))))) .skip)))) = _
  have eqZero : (BitVec.ofNat 64 refs == BitVec.ofNat 64 0) = decide (refs=0) := by
    simp only [bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt refsBound,Nat.zero_mod]
  have refEq : (BitVec.ofNat 64 refs = BitVec.ofNat 64 0) ↔ refs=0 := by
    constructor
    · intro h
      have h := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt refsBound,Nat.zero_mod] using h
    · intro h; subst refs; rfl
  by_cases zero : refs = 0
  all_goals simp [Symbolic.exec,Symbolic.eval,Symbolic.read,choiceEnv,choiceBase,choiceAfter,
    keep,LexState.names,LaserFragment.fn_935,u64,Ty.accepts,eqZero,refEq,zero,unsigned_eq,unsigned_gt,
    Nat.mod_eq_of_lt refsBound,Nat.mod_eq_of_lt countBound,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem choice_reads (refs count : Nat) :
    Symbolic.read (choiceAfter refs count) "$shortCircuitResult128" = .ok (.bool (choiceFlag refs count)) := by
  by_cases zero : refs=0 <;> simp [choiceAfter,choiceBase,choiceEnv,choiceFlag,Symbolic.read,Option.toExcept,zero]


def prepCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.skip)
      (Stmt.seq
        (Stmt.skip)
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.seq
              (Stmt.skip)
              (Stmt.skip)))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.skip))))))
theorem prep_shape : Declaration.choicePrep = prepCode := rfl
theorem cond_shape : Declaration.choiceCond = .andThen
  (.binary .eq .unsigned (.local "s@5117.nref") (.lit (u64 0)))
  (.binary .gt .unsigned (.local "s@5117.ntok") (.lit (u64 0))) := rfl

theorem prep_execV (env : Symbolic.Env) :
    Symbolic.exec shapeRoot.locals keep noLengths env Declaration.choicePrep = .ok (env,none) := by
  rw [prep_shape]; rfl

theorem conditionV (refs count : Nat) (refsBound : refs < 2^64) (countBound : count < 2^64) :
    Symbolic.eval (choiceEnv refs count) noLengths Declaration.choiceCond = .ok (.bool (choiceFlag refs count)) := by
  have refEq : (BitVec.ofNat 64 refs = BitVec.ofNat 64 0) ↔ refs=0 := by
    constructor
    · intro h
      have h := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt refsBound,BitVec.toNat_zero] using h
    · intro h; subst refs; rfl
  by_cases zero : refs = 0
  all_goals simp [cond_shape,Symbolic.eval,Symbolic.read,choiceEnv,choiceFlag,u64,unsigned_eq,unsigned_gt,bits_beq,refEq,zero,
    Width.bits,Nat.mod_eq_of_lt refsBound,Nat.mod_eq_of_lt countBound,Value.asBool,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

#print axioms conditionV

end S4Shape.V2.RootJoint.SnapshotCopy.Declaration.ChoiceScalar
