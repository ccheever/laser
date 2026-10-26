import S4Shape.V2.RootMemory.InitialArithmetic

-- @ref LLP 0002.003#118-s4-the-route — compose small snapshots for the quoted root's assertion prefix.
namespace S4Shape.V2.RootMemory.InitialAssertions
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit.Init (env lengths)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem pure_ite_true
    (preparation : Symbolic.exec locals readonly lens environment prep = .ok (middle,none))
    (test : Symbolic.eval middle lens condition = .ok (.bool true))
    (branch : Symbolic.exec locals readonly lens middle yes = .ok result) :
    Symbolic.exec locals readonly lens environment (.ite prep condition yes no) = .ok result := by
  simp only [Symbolic.exec,preparation,test,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte]
  exact branch

macro "assertion_simple" : tactic => `(tactic|
  (simp (maxSteps := 100000) (disch := omega) [Symbolic.eval,Symbolic.read,env,lengths,
    List.find?,Option.toExcept,unsigned_eq .w64,unsigned_le .w64,unsigned_ge .w64,
    unsigned_lt .w64,unsigned_gt .w64,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,
    u64,u32,Value.asBool,Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> first | rfl | omega))

macro "assertion_eval" : tactic => `(tactic|
  first
    | (apply InitialArithmetic.padded_safe <;> first | rfl | assertion_simple | omega)
    | (apply InitialArithmetic.doubled_safe <;> first | rfl | assertion_simple | omega)
    | (apply InitialArithmetic.token_bound_safe <;> first | rfl | assertion_simple | omega)
    | (apply InitialArithmetic.source_length_equal <;> first | rfl | assertion_simple | omega)
    | (apply InitialArithmetic.capacity_covers <;> first | rfl | assertion_simple | omega)
    | assertion_simple)

theorem assertions_exec (hn : a.n ≤ 16777214) (hc : 2*a.n+1 ≤ a.tokenCapacity)
    (hcap : a.tokenCapacity < 2^53) :
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames) (lengths a) (env a)
      InitialScalar.first = .ok (InitialScalar.assertEnv a,none) := by
  have n64 : a.n < 2^64 := by omega
  have cap64 : a.tokenCapacity < 2^64 := by omega
  have pad64 : a.n+64 < 2^64 := by omega
  have mul64 : a.n*2 < 2^64 := by omega
  have sum64 : a.n*2+1 < 2^64 := by omega
  apply Symbolic.pure_seq
  ·
    apply Symbolic.pure_seq
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_guard
            assertion_eval
          ·
            rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_guard
            assertion_eval
          ·
            rfl
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_guard
            assertion_eval
          ·
            rfl
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := .bool true)
            · assertion_eval
            · rfl
            · decide
            · rfl
          ·
            apply pure_ite_true
            ·
              rfl
            · assertion_eval
            ·
              apply Symbolic.pure_seq
              ·
                apply Symbolic.pure_seq
                ·
                  apply Symbolic.pure_seq
                  ·
                    rfl
                  ·
                    rfl
                ·
                  apply Symbolic.pure_seq
                  ·
                    rfl
                  ·
                    apply Symbolic.pure_guard
                    assertion_eval
              ·
                apply Symbolic.pure_seq
                ·
                  apply Symbolic.pure_seq
                  ·
                    rfl
                  ·
                    rfl
                ·
                  apply Symbolic.pure_seq
                  ·
                    apply Symbolic.pure_guard
                    assertion_eval
                  ·
                    apply Symbolic.pure_seq
                    ·
                      rfl
                    ·
                      apply Symbolic.pure_assign (value := .bool true)
                      · assertion_eval
                      · rfl
                      · decide
                      · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_guard
            assertion_eval
          ·
            apply Symbolic.pure_seq
            ·
              rfl
            ·
              rfl
  ·
    apply Symbolic.pure_seq
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_guard
            assertion_eval
          ·
            rfl
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := .bool true)
            · assertion_eval
            · rfl
            · decide
            · rfl
          ·
            apply pure_ite_true
            ·
              rfl
            · assertion_eval
            ·
              apply Symbolic.pure_seq
              ·
                rfl
              ·
                apply Symbolic.pure_seq
                ·
                  rfl
                ·
                  apply Symbolic.pure_assign (value := .bool true)
                  · assertion_eval
                  · rfl
                  · decide
                  · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_guard
            assertion_eval
          ·
            rfl
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            rfl
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            apply Symbolic.pure_seq
            ·
              rfl
            ·
              rfl

#print axioms assertions_exec
end S4Shape.V2.RootMemory.InitialAssertions
