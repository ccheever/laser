import S4Shape.V2.Root.ProgressLiteralSyntax
import Validator.Showcase.LexerCore.RootInit.Scalar

/-!
[observed] Scalar initialization is evaluated on the literal V2 subtrees. The
frozen input bounds and arithmetic leaves are reused, without optimizer proofs.
-- @ref LLP 0002.003#118-s4-the-route — the first concrete region of per-instance root replay.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def scalarEnv (a : EntryInput) : Symbolic.Env :=
  [("count@5214",u64 1),("s@5117.second",u32 0),("s@5117.first",u32 0),
   ("s@5117.seen",u64 0),("s@5117.base",u64 0),("s@5117.line",u32 0),
   ("s@5117.depth",u64 0),("s@5117.nref",u64 0),("s@5117.ntok",u64 0),
   ("$shortCircuitResult21",.bool true),("$shortCircuitResult21",.bool true),
   ("$shortCircuitResult9",.bool true),("$shortCircuitResult9",.bool true)] ++ RootSplit.Init.env a

private theorem prepared_if_true {prep yes no : Stmt} {condition : Expr}
    (prepared : Symbolic.exec locals readonly lengths env prep = .ok (mid,none))
    (test : Symbolic.eval mid lengths condition = .ok (.bool true))
    (branch : Symbolic.exec locals readonly lengths mid yes = .ok result) :
    Symbolic.exec locals readonly lengths env (.ite prep condition yes no) = .ok result := by
  simpa only [Symbolic.exec,prepared,test,Value.asBool,Bind.bind,Except.bind,
    Pure.pure,Except.pure,↓reduceIte] using branch

private theorem add64_bits (n : Nat) : BitVec.ofNat 64 n + 64#64 = BitVec.ofNat 64 (n+64) :=
  (BitVec.ofNat_add n 64).symm
private theorem mul2_bits (n : Nat) : BitVec.ofNat 64 n * 2#64 = BitVec.ofNat 64 (n*2) :=
  (BitVec.ofNat_mul n 2).symm
private theorem add1_bits (n : Nat) : BitVec.ofNat 64 n + 1#64 = BitVec.ofNat 64 (n+1) :=
  (BitVec.ofNat_add n 1).symm

macro "literal_init_eval" : tactic => `(tactic|
  (simp (maxSteps := 10000) (disch := omega) [
    Symbolic.eval,Symbolic.read,List.find?,RootSplit.Init.env,RootSplit.Init.lengths,
    RootSplit.Init.add_eval,RootSplit.Init.mul_eval,evalBinary,
    unsigned_eq .w64,unsigned_le .w64,unsigned_ge .w64,unsigned_lt .w64,
    unsigned_gt .w64,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,
    safeResult,Value.asInt,integer,BEq.beq,instBEqBinOp.beq,
    instBEqSignedness.beq,instBEqWidth.beq,BinOp.ctorIdx,Signedness.ctorIdx,
    u64,u32,Value.asBool,Width.bits,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure] <;>
    (try simp only [add64_bits,mul2_bits,add1_bits]) <;>
    (try simp (disch := omega) only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt,decide_eq_true_eq]) <;> omega))

theorem scalar_exec (a : EntryInput) (hn : a.n ≤ 16777214)
    (hc : 2*a.n+1 ≤ a.tokenCapacity) (hcap : a.tokenCapacity < 2^53) :
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames)
      (RootSplit.Init.lengths a) (RootSplit.Init.env a) scalars = .ok (scalarEnv a,none) := by
  have n64 : a.n < 2^64 := by omega
  have cap64 : a.tokenCapacity < 2^64 := by omega
  have pad64 : a.n+64 < 2^64 := by omega
  have mul64 : a.n*2 < 2^64 := by omega
  have sum64 : a.n*2+1 < 2^64 := by omega
  have sa := safe_size_add a.n 64 (by omega)
  have sm := RootSplit.Init.safe_size_mul a.n 2 (by omega) n64 (by decide)
  have ss := safe_size_add (a.n*2) 1 (by omega)
  have ni : (a.n : Int) ≤ 16777214 := by omega
  have pp : 0 ≤ (a.n : Int)+64 := by omega
  have mm : 0 ≤ (a.n : Int)*2 := by omega
  have sp : 0 ≤ (a.n : Int)*2+1 := by omega
  have pi : (a.n : Int)+64 ≤ 9007199254740991 := by omega
  have mi : (a.n : Int)*2 ≤ 9007199254740991 := by omega
  have si : (a.n : Int)*2+1 ≤ 9007199254740991 := by omega
  have ci : (a.n : Int)*2+1 ≤ a.tokenCapacity := by omega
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
            apply Symbolic.pure_seq
            ·
              rfl
            ·
              rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              literal_init_eval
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
              literal_init_eval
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
              literal_init_eval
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
              · literal_init_eval
              · rfl
              · decide +kernel
              · rfl
            ·
              apply prepared_if_true
              ·
                rfl
              · literal_init_eval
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
                      literal_init_eval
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
                      literal_init_eval
                    ·
                      apply Symbolic.pure_seq
                      ·
                        rfl
                      ·
                        apply Symbolic.pure_assign (value := .bool true)
                        · literal_init_eval
                        · rfl
                        · decide +kernel
                        · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              literal_init_eval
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
              literal_init_eval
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
              · literal_init_eval
              · rfl
              · decide +kernel
              · rfl
            ·
              apply prepared_if_true
              ·
                rfl
              · literal_init_eval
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
                    · literal_init_eval
                    · rfl
                    · decide +kernel
                    · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              literal_init_eval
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
            apply Symbolic.pure_assign (value := u64 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
          ·
            apply Symbolic.pure_assign (value := u64 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
          ·
            apply Symbolic.pure_assign (value := u32 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
          ·
            apply Symbolic.pure_assign (value := u64 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u32 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
          ·
            apply Symbolic.pure_assign (value := u32 0)
            · literal_init_eval
            · rfl
            · decide +kernel
            · rfl
        ·
          apply Symbolic.pure_seq
          ·
            rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 1)
              · literal_init_eval
              · rfl
              · decide +kernel
              · rfl
            ·
              rfl

#print axioms scalar_exec
end S4Shape.V2.RootProgress.Literal
