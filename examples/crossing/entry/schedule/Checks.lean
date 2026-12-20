-- @ref LLP 0049.017.013.015#checked-arithmetic
example : Quad.decode 0x6fbf0862 = some (.accumulate 2 3 255) ∧
    Quad.decode 0x6f804000 = none ∧ Quad.decode 0x6f400000 = none ∧
    Quad.decode 0x6f880020 = none ∧ Quad.decode 0x6f820100 = none ∧
    Quad.decode 0x6f820028 = none := by decide +kernel

-- All three operands alias. Updating lane one early would change
-- the product in the later lanes. Use values beyond {0,1}.
private def env : Env := Quad.set [] 0 fun i =>
  .lit (match i with | 0 => 0xffffffff | 1 => 3 | 2 => 7 | _ => 0x80000000)
private def readLanes (inputs : Inputs) (r : Env) : Option (List Word) := do
  let xs ← Quad.get r 0
  return (List.range 4).map fun i => (xs i).eval inputs (fun _ => 0)
private def seen := readLanes (fun _ => 0)
private def group (ws : List Nat) := do
  let op ← Quad.decode 0x6fa00000
  let f ← Batch.File.math {regs := env} ws none op
  seen f.regs
private def single (ws : List Nat) := do
  let op ← Quad.decode 0x6fa00000
  Quad.apply ws 0 false env 0 (fun r _ => do
    return .done (.lit 0) (.lit 0) ((← seen r).map fun (v : Word) => E.lit v.toNat)) op

example : group [32] = some [0xfffffffc,12,28,0] ∧ group [] = none ∧
    single [32] = some (.done (.lit 0) (.lit 0) [.lit 0xfffffffc,.lit 12,.lit 28,.lit 0]) ∧
    single [] = none := by decide +kernel

-- One subtraction and the quotient and remainder identities for every
-- in-range count. This local lemma does not count trips of the decoded program.
example (n : Nat) (lo : 8 ≤ n) (hi : n < 2^32) :
    let r := BitVec.ofNat 32 n - 8
    (8 ≤ r.toNat ↔ 16 ≤ n) ∧ (r-8+8).toNat = n-8 ∧
    (n-8)/8 + 1 = n/8 ∧ (n-8)%8 = n%8 := by
  simp only [BitVec.sub_add_cancel,BitVec.toNat_sub,BitVec.toNat_ofNat,
    show (8 : Word).toNat = 8 from rfl]
  omega

-- Compare every register alias partition and lane to a scalar oracle.
-- Neither the expected values nor the initial pattern call E.product.
private def scalar (r j : Nat) : Nat :=
  (0xffffffff - 0x172351e5 * r - 0x378a2563 * j) % 2^32

private def checkLanes (a b i : Nat) : Bool := Id.run do
  let src := ([0,1,2] : List Nat).foldl
    (fun rs r => Quad.set rs r (fun j => .arg (4*r+j))) []
  let inputs : Inputs := fun j => BitVec.ofNat 32 (scalar (j/4) (j%4))
  let expect := (List.range 4).map fun j =>
    BitVec.ofNat 32 (scalar 0 j + scalar a j * scalar b i)
  let some op := Quad.decode (0x6f800000 + a*32 + b*65536 + i%2*2097152 + i/2*2048)
    | return false
  let some f := Batch.File.math {regs := src} [32] none op | return false
  let some (.done _ _ values) := Quad.apply [32] 0 false src 0 (fun r _ => do
    return .done (.lit 0) (.lit 0) ((← readLanes inputs r).map fun v => E.lit v.toNat)) op
    | return false
  return readLanes inputs f.regs == some expect && values == expect.map (fun v => E.lit v.toNat)

example : [(0,0),(0,1),(1,0),(1,1),(1,2)].all
    (fun p => (List.range 4).all (checkLanes p.1 p.2)) = true := by decide +kernel

-- The normalized low word of R - 8 + 2^32 is still R - 8.
-- Its unsigned comparison can only narrow a range when R ≥ 8.
private def wrapped : E :=
  .calc .plus (.calc .minus (.arg 1) (.lit 8)) (.lit (2^32))

example : Batch.threshold 7 8 (Batch.counter wrapped) = none ∧
    Batch.threshold 8 8 (Batch.counter wrapped) = some 16 ∧
    Batch.threshold 8 1 (Batch.counter (.calc .plus (.arg 1) (.lit 4))) = none := by
  decide +kernel

-- For every point, including size-indexed ones, prove what the
-- Graph.send guard means when it admits an incoming physical count.
private theorem readCounter (known : Option Nat) (x : E) (a m : Inputs)
    (correct : ∀ n, known = some n → a 1 = BitVec.ofNat 32 n) :
    (Batch.Counts.fold known (Batch.counter x)).eval a m = x.eval a m := by
  cases known with
  | none => exact Batch.counter_ok x a m
  | some n =>
    exact (Batch.Counts.reduced m (correct n rfl) _).trans (Batch.counter_ok x a m)

theorem incomingCount (p : Batch.Point) (known : Option Nat) (count want : E) (a m : Inputs)
    (correct : ∀ n, known = some n → a 1 = BitVec.ofNat 32 n)
    (edge : Batch.Counts.fold known (Batch.counter count) =
      Batch.Counts.fold known (Batch.counter (p.encode want))) :
    (count.eval a m) + BitVec.ofNat 32 p.bias = want.eval a m := by
  rw [← readCounter known count a m correct, edge, readCounter known _ a m correct]
  exact p.recover want a m

theorem counterBranch {lo k n v : Nat} (x : E) (a m : Inputs)
    (cnt : a 1 = BitVec.ofNat 32 n) (fits : n < 2^32) (lower : lo ≤ n)
    (h : Batch.threshold lo k (Batch.counter x) = some v) :
    (x.eval a m).toNat < k ↔ n < v := by
  rw [← Batch.counter_ok x a m]
  exact Batch.threshold_ok a m cnt fits lower h
