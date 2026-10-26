import S4Shape.V2.RootMemory.InitialScalar

-- @ref LLP 0002.003#118-s4-the-route — evaluate nested literal initialization expressions by small arithmetic snapshots.
namespace S4Shape.V2.RootMemory.InitialArithmetic
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def n : Expr := .local "n@4773"
def capacity : Expr := .local "tok_cap@4807"
def padded : Expr := .binary .add .unsigned n (.lit (u64 64))
def doubled : Expr := .binary .mul .unsigned n (.lit (u64 2))
def tokenBound : Expr := .binary .add .unsigned doubled (.lit (u64 1))

private theorem binary (left : Symbolic.eval environment lens x = .ok vx)
    (right : Symbolic.eval environment lens y = .ok vy) (operation : evalBinary op sign vx vy = .ok value) :
    Symbolic.eval environment lens (.binary op sign x y) = .ok value := by
  simp only [Symbolic.eval,left,right,operation,Bind.bind,Except.bind]

theorem eval_padded (readN : Symbolic.eval environment lens n = .ok (u64 size)) :
    Symbolic.eval environment lens padded = .ok (u64 (size+64)) :=
  binary readN rfl (RootSplit.Init.add_eval _ _)

theorem eval_doubled (readN : Symbolic.eval environment lens n = .ok (u64 size)) :
    Symbolic.eval environment lens doubled = .ok (u64 (size*2)) :=
  binary readN rfl (RootSplit.Init.mul_eval _ _)

theorem eval_token_bound (readN : Symbolic.eval environment lens n = .ok (u64 size)) :
    Symbolic.eval environment lens tokenBound = .ok (u64 (size*2+1)) :=
  binary (eval_doubled readN) rfl (RootSplit.Init.add_eval _ _)

theorem padded_safe (readN : Symbolic.eval environment lens n = .ok (u64 size))
    (small : size ≤ 16777214) :
    Symbolic.eval environment lens (.safe .add .unsigned n (.lit (u64 64)) 0 9007199254740991) =
      .ok (.bool true) :=
  RootSplit.Init.safe_expr readN rfl (safe_size_add size 64 (by omega))

theorem doubled_safe (readN : Symbolic.eval environment lens n = .ok (u64 size))
    (small : size ≤ 16777214) :
    Symbolic.eval environment lens (.safe .mul .unsigned n (.lit (u64 2)) 0 9007199254740991) =
      .ok (.bool true) :=
  RootSplit.Init.safe_expr readN rfl (RootSplit.Init.safe_size_mul size 2 (by omega) (by omega) (by decide))

theorem token_bound_safe (readN : Symbolic.eval environment lens n = .ok (u64 size))
    (small : size ≤ 16777214) :
    Symbolic.eval environment lens (.safe .add .unsigned doubled (.lit (u64 1)) 0 9007199254740991) =
      .ok (.bool true) :=
  RootSplit.Init.safe_expr (eval_doubled readN) rfl (safe_size_add (size*2) 1 (by omega))

theorem source_length_equal (readN : Symbolic.eval environment lens n = .ok (u64 size))
    (length : Symbolic.eval environment lens (.len "b") = .ok (u64 (size+64))) :
    Symbolic.eval environment lens (.binary .eq .unsigned (.len "b") padded) = .ok (.bool true) := by
  apply binary length (eval_padded readN)
  simp [unsigned_eq .w64,u64]

theorem capacity_covers (readN : Symbolic.eval environment lens n = .ok (u64 size))
    (readCapacity : Symbolic.eval environment lens capacity = .ok (u64 cap))
    (small : size ≤ 16777214) (capSmall : cap < 2^53) (covered : size*2+1 ≤ cap) :
    Symbolic.eval environment lens (.binary .ge .unsigned capacity tokenBound) = .ok (.bool true) := by
  apply binary readCapacity (eval_token_bound readN)
  simp only [u64,unsigned_ge .w64]
  have less : (BitVec.ofNat 64 (size*2+1)).toNat ≤ (BitVec.ofNat 64 cap).toNat := by
    change (size*2+1)%2^64 ≤ cap%2^64
    have left := Nat.mod_eq_of_lt (show size*2+1 < 2^64 by omega)
    have right := Nat.mod_eq_of_lt (show cap < 2^64 by omega)
    omega
  exact congrArg (fun flag => (Except.ok (.bool flag) : EvalM Value)) (decide_eq_true less)

#print axioms eval_token_bound
#print axioms token_bound_safe
#print axioms capacity_covers
end S4Shape.V2.RootMemory.InitialArithmetic
