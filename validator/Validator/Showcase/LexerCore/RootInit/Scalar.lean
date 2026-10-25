import Validator.Showcase.LexerCore.RootInit.EntryFacts
import Validator.Showcase.LexerCore.Rules.PureIf

/-!
[inferred] Scalar certificates for the exact frozen initialization subtrees.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute entry assertions before touching scratch.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def first : Stmt := left fn.body
def second : Stmt := left (right fn.body)
def stores : Stmt := left (right (right fn.body))
def consumed : Stmt := left (left (right (right (right fn.body))))
def afterStores : Stmt := right (right (right fn.body))

def lengths (a : EntryInput) (name : Name) : EvalM Value :=
  if name = "b" then .ok (u64 (a.n+64)) else
  if name = "toks" then .ok (u64 a.tokenCapacity) else
  if name = "refs" then .ok (u64 20) else
  if name = "levels" ∨ name = "saved" then .ok (u64 5793) else
  .error "initialization descriptor not supplied"

def env (a : EntryInput) : Symbolic.Env :=
  [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]
def resultEnv (a : EntryInput) : Symbolic.Env :=
  [("$index41",u64 0),
   ("count@5214",u64 1),
   ("$initializer40",u64 1),
   ("s@5117.second",u32 0),
   ("s@5117.first",u32 0),
   ("s@5117.seen",u64 0),
   ("s@5117.base",u64 0),
   ("s@5117.line",u32 0),
   ("s@5117.depth",u64 0),
   ("s@5117.nref",u64 0),
   ("s@5117.ntok",u64 0),
   ("$initializer39",u32 0),
   ("$initializer38",u32 0),
   ("$initializer37",u64 0),
   ("$initializer36",u64 0),
   ("$initializer35",u32 0),
   ("$initializer34",u64 0),
   ("$initializer33",u64 0),
   ("$initializer32",u64 0),
   ("$recordField31",u32 0),
   ("$recordField30",u32 0),
   ("$recordField29",u64 0),
   ("$recordField28",u64 0),
   ("$recordField27",u32 0),
   ("$recordField26",u64 0),
   ("$recordField25",u64 0),
   ("$recordField24",u64 0),
   ("$shortCircuitResult21",.bool true),
   ("$rhs23",u64 5793),
   ("$lhs22",u64 5793),
   ("$shortCircuitResult21",.bool true),
   ("$shortCircuitLeft20",.bool true),
   ("$rhs19",u64 5793),
   ("$lhs18",u64 5793),
   ("$rhs17",u64 20),
   ("$lhs16",u64 20),
   ("$shortCircuitResult9",.bool true),
   ("$rhs15",u64 ((a.n * 2) + 1)),
   ("$rhs14",u64 1),
   ("$lhs13",u64 (a.n * 2)),
   ("$rhs12",u64 2),
   ("$lhs11",u64 a.n),
   ("$lhs10",u64 a.tokenCapacity),
   ("$shortCircuitResult9",.bool true),
   ("$shortCircuitLeft8",.bool true),
   ("$rhs7",u64 a.tokenCapacity),
   ("$lhs6",u64 a.tokenCapacity),
   ("$equalityRight5",u64 (a.n + 64)),
   ("$rhs4",u64 64),
   ("$lhs3",u64 a.n),
   ("$equalityLeft2",u64 (a.n+64)),
   ("$rhs1",u64 16777214),
   ("$lhs0",u64 a.n),
   ("n@4773",u64 a.n),
   ("tok_cap@4807",u64 a.tokenCapacity)]

theorem safe_size_mul (x y : Nat) (bound : x*y ≤ 9007199254740991)
    (xb : x < 2^64) (yb : y < 2^64) :
    safeResult .mul .unsigned (u64 x) (u64 y) 0 9007199254740991 = .ok true := by
  simp [safeResult,u64,Value.asInt,integer,Width.bits,BEq.beq,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt xb,Nat.mod_eq_of_lt yb]
  constructor <;> omega

theorem add_eval (x y : Nat) : evalBinary .add .unsigned (u64 x) (u64 y) = .ok (u64 (x+y)) := by
  unfold u64
  rw [unsigned_add .w64]
  exact congrArg (fun b => Except.ok (Value.bits .w64 b)) (BitVec.ofNat_add x y).symm

theorem mul_eval (x y : Nat) : evalBinary .mul .unsigned (u64 x) (u64 y) = .ok (u64 (x*y)) := by
  have h : evalBinary .mul .unsigned (u64 x) (u64 y) =
      .ok (.bits .w64 (BitVec.ofNat 64 x * BitVec.ofNat 64 y)) := by rfl
  exact h.trans (congrArg (fun b => Except.ok (Value.bits .w64 b)) (BitVec.ofNat_mul x y).symm)

theorem safe_expr {environment : Symbolic.Env} {lens : Name → EvalM Value}
    (hx : Symbolic.eval environment lens x = .ok vx) (hy : Symbolic.eval environment lens y = .ok vy)
    (h : safeResult op sign vx vy lo hi = .ok true) :
    Symbolic.eval environment lens (.safe op sign x y lo hi) = .ok (.bool true) := by
  simp only [Symbolic.eval,hx,hy,h,Bind.bind,Except.bind,Pure.pure,Except.pure]

macro "init_eval" : tactic => `(tactic|
  (simp (maxSteps := 100000) (disch := omega) [
    Symbolic.eval,Symbolic.read,List.find?,env,lengths,
    unsigned_eq .w64,unsigned_le .w64,unsigned_ge .w64,unsigned_add .w64,
    evalBinary,safeResult,Value.asInt,integer,BEq.beq,instBEqBinOp.beq,
    instBEqSignedness.beq,instBEqWidth.beq,BinOp.ctorIdx,Signedness.ctorIdx,
    unsigned_lt .w64,unsigned_gt .w64,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,
    safe_size_mul,safe_size_add,
    u64,u32,Value.asBool,Width.bits,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,
    ← BitVec.ofNat_add,← BitVec.ofNat_mul] <;> first | rfl | omega))

theorem scalar_run (hn : a.n ≤ 16777214) (hc : 2*a.n+1 ≤ a.tokenCapacity)
    (hcap : a.tokenCapacity < 2^53) :
    Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) (env a)
      (.seq first second) = .ok (resultEnv a,none) := by
  have n64 : a.n < 2^64 := by omega
  have cap64 : a.tokenCapacity < 2^64 := by omega
  have pad64 : a.n+64 < 2^64 := by omega
  have mul64 : a.n*2 < 2^64 := by omega
  have sum64 : a.n*2+1 < 2^64 := by omega
  have sa := safe_size_add a.n 64 (by omega)
  have sm := safe_size_mul a.n 2 (by omega) n64 (by decide)
  have ss := safe_size_add (a.n*2) 1 (by omega)
  have pp : 0 ≤ (a.n : Int)+64 := by omega
  have mm : 0 ≤ (a.n : Int)*2 := by omega
  have sp : 0 ≤ (a.n : Int)*2+1 := by omega
  have ni : (a.n : Int) ≤ 16777214 := by omega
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
              apply Symbolic.pure_assign (value := u64 a.n)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := u64 16777214)
              ·
                init_eval
              · rfl
              · decide
              · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              init_eval
            ·
              apply Symbolic.pure_assign (value := u64 (a.n+64))
              ·
                init_eval
              · rfl
              · decide
              · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 a.n)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := u64 64)
              ·
                init_eval
              · rfl
              · decide
              · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              exact safe_expr (by rfl) (by rfl) (safe_size_add a.n 64 (by omega))
            ·
              apply Symbolic.pure_assign (value := u64 (a.n + 64))
              ·
                change evalBinary .add .unsigned (u64 a.n) (u64 64) = .ok (u64 (a.n + 64))
                exact add_eval _ _
              · rfl
              · decide
              · rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              init_eval
            ·
              apply Symbolic.pure_assign (value := u64 a.tokenCapacity)
              ·
                init_eval
              · rfl
              · decide
              · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 a.tokenCapacity)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := .bool true)
              ·
                init_eval
              · rfl
              · decide
              · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := .bool true)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_if_true
              · init_eval
              ·
                apply Symbolic.pure_seq
                ·
                  apply Symbolic.pure_seq
                  ·
                    apply Symbolic.pure_seq
                    ·
                      apply Symbolic.pure_assign (value := u64 a.tokenCapacity)
                      ·
                        init_eval
                      · rfl
                      · decide
                      · rfl
                    ·
                      apply Symbolic.pure_assign (value := u64 a.n)
                      ·
                        init_eval
                      · rfl
                      · decide
                      · rfl
                  ·
                    apply Symbolic.pure_seq
                    ·
                      apply Symbolic.pure_assign (value := u64 2)
                      ·
                        init_eval
                      · rfl
                      · decide
                      · rfl
                    ·
                      apply Symbolic.pure_guard
                      exact safe_expr (by rfl) (by rfl) (safe_size_mul a.n 2 (by omega) (by omega) (by omega))
                ·
                  apply Symbolic.pure_seq
                  ·
                    apply Symbolic.pure_seq
                    ·
                      apply Symbolic.pure_assign (value := u64 (a.n * 2))
                      ·
                        change evalBinary .mul .unsigned (u64 a.n) (u64 2) = .ok (u64 (a.n * 2))
                        exact mul_eval _ _
                      · rfl
                      · decide
                      · rfl
                    ·
                      apply Symbolic.pure_assign (value := u64 1)
                      ·
                        init_eval
                      · rfl
                      · decide
                      · rfl
                  ·
                    apply Symbolic.pure_seq
                    ·
                      apply Symbolic.pure_guard
                      exact safe_expr (by rfl) (by rfl) (safe_size_add (a.n * 2) 1 (by omega))
                    ·
                      apply Symbolic.pure_seq
                      ·
                        apply Symbolic.pure_assign (value := u64 ((a.n * 2) + 1))
                        ·
                          change evalBinary .add .unsigned (u64 (a.n * 2)) (u64 1) = .ok (u64 ((a.n * 2) + 1))
                          exact add_eval _ _
                        · rfl
                        · decide
                        · rfl
                      ·
                        apply Symbolic.pure_assign (value := .bool true)
                        ·
                          init_eval
                        · rfl
                        · decide
                        · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              init_eval
            ·
              apply Symbolic.pure_seq
              ·
                apply Symbolic.pure_assign (value := u64 20)
                ·
                  init_eval
                · rfl
                · decide
                · rfl
              ·
                apply Symbolic.pure_assign (value := u64 20)
                ·
                  init_eval
                · rfl
                · decide
                · rfl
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
              init_eval
            ·
              apply Symbolic.pure_assign (value := u64 5793)
              ·
                init_eval
              · rfl
              · decide
              · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 5793)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := .bool true)
              ·
                init_eval
              · rfl
              · decide
              · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := .bool true)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_if_true
              · init_eval
              ·
                apply Symbolic.pure_seq
                ·
                  apply Symbolic.pure_assign (value := u64 5793)
                  ·
                    init_eval
                  · rfl
                  · decide
                  · rfl
                ·
                  apply Symbolic.pure_seq
                  ·
                    apply Symbolic.pure_assign (value := u64 5793)
                    ·
                      init_eval
                    · rfl
                    · decide
                    · rfl
                  ·
                    apply Symbolic.pure_assign (value := .bool true)
                    ·
                      init_eval
                    · rfl
                    · decide
                    · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_guard
              init_eval
            ·
              apply Symbolic.pure_assign (value := u64 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := u64 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u32 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := u64 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := u32 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u32 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_seq
              ·
                apply Symbolic.pure_assign (value := u64 0)
                ·
                  init_eval
                · rfl
                · decide
                · rfl
              ·
                apply Symbolic.pure_assign (value := u64 0)
                ·
                  init_eval
                · rfl
                · decide
                · rfl
  ·
    apply Symbolic.pure_seq
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u32 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u32 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u32 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
    ·
      apply Symbolic.pure_seq
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u32 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u64 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
      ·
        apply Symbolic.pure_seq
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u32 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_assign (value := u32 0)
            ·
              init_eval
            · rfl
            · decide
            · rfl
        ·
          apply Symbolic.pure_seq
          ·
            apply Symbolic.pure_assign (value := u64 1)
            ·
              init_eval
            · rfl
            · decide
            · rfl
          ·
            apply Symbolic.pure_seq
            ·
              apply Symbolic.pure_assign (value := u64 1)
              ·
                init_eval
              · rfl
              · decide
              · rfl
            ·
              apply Symbolic.pure_assign (value := u64 0)
              ·
                init_eval
              · rfl
              · decide
              · rfl

#print axioms scalar_run
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
