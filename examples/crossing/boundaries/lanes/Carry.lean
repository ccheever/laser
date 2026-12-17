-- @ref LLP 0049.012.001#revision — the caller's batch premise is
-- explicit. The machine step itself is valid even for overflowing seeds.
namespace Laser.Machine

def bounded (x : Word) (n : Nat) := ∀ i, i < 8 → (lane x i).toNat ≤ n

theorem combine (x y : Word) (a b : Nat) (hx : bounded x a) (hy : bounded y b)
    (lt : a + b < 256) :
    bounded (byteAdd x y) (a+b) ∧
    byteTotal (byteAdd x y) 8 = byteTotal x 8 + byteTotal y 8 := by
  have step (i : Nat) (hi : i < 8) :
      (lane (byteAdd x y) i).toNat = (lane x i).toNat + (lane y i).toNat := by
    rw [byteAdd, lane_pack _ _ hi, BitVec.toNat_ofNat]
    exact Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt (Nat.add_le_add (hx i hi) (hy i hi)) lt)
  constructor
  · intro i hi
    rw [step _ hi]
    exact Nat.add_le_add (hx i hi) (hy i hi)
  · suffices h : ∀ n, n ≤ 8 → byteTotal (byteAdd x y) n = byteTotal x n + byteTotal y n from h 8 (by decide)
    intro n hn
    induction n with
    | zero => rfl
    | succ n ih =>
      simp only [byteTotal, step n (by omega), ih (by omega)]
      omega

theorem pop (x : Word) : bounded (bytePop x) 8 ∧ byteTotal (bytePop x) 8 = ones 64 x := by
  let w := fun _ : Nat => x
  have eq (i : Nat) (hi : i < 8) :
      lane (bytePop x) i = (Lanes.count (.word 0)).read w i := by
    rw [bytePop, lane_pack _ _ hi]
    rfl
  constructor
  · intro i hi
    rw [eq _ hi]
    exact read_le ..
  · suffices h : ∀ n, n ≤ 8 → byteTotal (bytePop x) n = sumLanes w (.count (.word 0)) n by
      rw [h 8 (by decide), sum_exact]
    intro n hn
    induction n with
    | zero => rfl
    | succ n ih => rw [byteTotal, sumLanes, eq _ (by omega), ih (by omega)]

theorem forward (xs : List Word) (limit : Nat) (h : ∀ x ∈ xs, bounded x limit)
    (seed : Word) (n : Nat) (start : bounded seed n) (safe : n + xs.length * limit < 256) :
    bounded (xs.foldl byteAdd seed) (n + xs.length * limit) ∧
    byteTotal (xs.foldl byteAdd seed) 8 =
      byteTotal seed 8 + (xs.map fun x => byteTotal x 8).sum := by
  induction xs generalizing seed n with
  | nil => simpa using start
  | cons x xs ih =>
    rw [List.length_cons, Nat.succ_mul] at safe
    obtain ⟨hx, rest⟩ := List.forall_mem_cons.mp h
    obtain ⟨hb, ht⟩ := combine seed x n limit start hx (by omega)
    obtain ⟨bound, exactSum⟩ := ih rest _ (n + limit) hb (by omega)
    rw [List.foldl_cons, List.length_cons, Nat.succ_mul, List.map_cons, List.sum_cons]
    constructor
    · rw [show n + (xs.length * limit + limit) = n + limit + xs.length * limit by omega]
      exact bound
    · rw [exactSum, ht, Nat.add_assoc]

theorem chain (xs : List Word) (limit : Nat) (safe : xs.length * limit < 256)
    (h : ∀ x ∈ xs, bounded x limit) :
    byteTotal (xs.foldl byteAdd 0) 8 = (xs.map fun x => byteTotal x 8).sum := by
  have zero : bounded 0 0 := by intro i _; simp [lane]
  rw [(forward xs limit h _ 0 zero (by omega)).2, show byteTotal 0 8 = 0 by rfl, Nat.zero_add]

theorem batch (xs : List Word) (h : xs.length ≤ 31) :
    byteTotal ((xs.map bytePop).foldl byteAdd 0) 8 = (xs.map (ones 64)).sum := by
  have ok : (xs.map bytePop).length * 8 < 256 := by rw [List.length_map]; omega
  have b : ∀ x ∈ xs.map bytePop, bounded x 8 := by
    intro x hx
    obtain ⟨w, _, rfl⟩ := List.mem_map.mp hx
    exact (pop w).1
  rw [chain _ _ ok b, List.map_map]
  simp only [Function.comp_def, (pop _).2]

-- The first packet is the split operation. Check the exact four
-- portable results against the result of deserializing its IR.
set_option maxRecDepth 4096 in
example : portable packet0 = some [
    .add8 (.input 0) (.pop8 (.input 4)), .add8 (.input 1) (.pop8 (.input 5)),
    .add8 (.input 2) (.pop8 (.input 6)), .add8 (.input 3) (.pop8 (.input 7))] := by rfl

example : portable packet1 = some [.binary .add (.sum8 (.input 0)) (.sum8 (.input 1))] := by rfl

private def twicePop (p : Word × Word) := byteAdd (bytePop p.1) (bytePop p.2)

theorem paired_batch (xs : List (Word × Word)) (h : xs.length ≤ 15) :
    byteTotal ((xs.map twicePop).foldl byteAdd 0) 8 =
      (xs.map fun p => ones 64 p.1 + ones 64 p.2).sum := by
  have step (p : Word × Word) :
      bounded (twicePop p) 16 ∧ byteTotal (twicePop p) 8 = ones 64 p.1 + ones 64 p.2 := by
    have s := combine _ _ 8 8 (pop p.1).1 (pop p.2).1 (by decide)
    rw [(pop p.1).2, (pop p.2).2] at s
    exact s
  have ok : (xs.map twicePop).length * 16 < 256 := by rw [List.length_map]; omega
  have b : ∀ x ∈ xs.map twicePop, bounded x 16 := by
    intro x hx
    obtain ⟨p, _, rfl⟩ := List.mem_map.mp hx
    exact (step p).1
  rw [chain _ _ ok b, List.map_map]
  simp only [Function.comp_def, (step _).2]

set_option maxRecDepth 4096 in
example : portable packet3 = some [
    .add8 (.input 0) (.add8 (.pop8 (.input 4)) (.pop8 (.input 8))),
    .add8 (.input 1) (.add8 (.pop8 (.input 5)) (.pop8 (.input 9))),
    .add8 (.input 2) (.add8 (.pop8 (.input 6)) (.pop8 (.input 10))),
    .add8 (.input 3) (.add8 (.pop8 (.input 7)) (.pop8 (.input 11)))] := by rfl

example : portable packet4 = some [.binary .add
    (.binary .add (.sum8 (.input 0)) (.sum8 (.input 1)))
    (.binary .add (.sum8 (.input 2)) (.sum8 (.input 3)))] := by rfl

-- Reset to zero in each batch. In this statement the partition is
-- supplied by the caller. Its flattening is the input in encounter order.
theorem batches (parts : List (List Word)) (h : ∀ p ∈ parts, p.length ≤ 31) (acc : Nat) :
    parts.foldl (fun total p => total + byteTotal ((p.map bytePop).foldl byteAdd 0) 8) acc =
      acc + (parts.flatten.map (ones 64)).sum := by
  induction parts generalizing acc with
  | nil => simp
  | cons p ps ih =>
    obtain ⟨hp, rest⟩ := List.forall_mem_cons.mp h
    rw [List.foldl_cons, batch p hp, ih rest, List.flatten_cons, List.map_append,
        List.sum_append, Nat.add_assoc]

theorem pairs (parts : List (List (Word × Word))) (h : ∀ p ∈ parts, p.length ≤ 15)
    (tail : List Word) (one : tail.length ≤ 1) (acc : Nat) :
    parts.foldl (fun total p => total + byteTotal ((p.map twicePop).foldl byteAdd 0) 8) acc +
      byteTotal ((tail.map bytePop).foldl byteAdd 0) 8 =
      acc + (parts.flatten.map fun p => ones 64 p.1 + ones 64 p.2).sum + (tail.map (ones 64)).sum := by
  induction parts generalizing acc with
  | nil => rw [batch tail (by omega)]; simp
  | cons p ps ih =>
    obtain ⟨hp, rest⟩ := List.forall_mem_cons.mp h
    rw [List.foldl_cons, paired_batch p hp, ih rest, List.flatten_cons, List.map_append,
        List.sum_append, Nat.add_assoc acc]

theorem fits (xs : List Word) (h : xs.length < 2^32) :
    (xs.map (ones 64)).sum < 2^64 := by
  suffices total : (xs.map (ones 64)).sum ≤ xs.length * 64 by omega
  clear h
  induction xs with
  | nil => simp
  | cons x xs ih =>
    rw [List.map_cons, List.sum_cons, List.length_cons, Nat.succ_mul]
    have := ones_le 64 x
    omega

-- @ref LLP 0049.012.001#odd-rows — changing the read order is
-- allowed because the optional row and all pairs fit in one byte.
theorem odd_row (xs : List (Word × Word)) (h : xs.length ≤ 15) (x : Word) :
    let step := xs.map twicePop
    let first := step.foldl byteAdd (bytePop x)
    let last := byteAdd (step.foldl byteAdd 0) (bytePop x)
    byteTotal first 8 = byteTotal last 8 ∧
    byteTotal last 8 = (xs.map fun p => ones 64 p.1 + ones 64 p.2).sum + ones 64 x := by
  have bound : ∀ y ∈ xs.map twicePop, bounded y 16 := by
    intro y hy
    obtain ⟨p, _, rfl⟩ := List.mem_map.mp hy
    exact (combine _ _ 8 8 (pop p.1).1 (pop p.2).1 (by decide)).1
  have zero : bounded 0 0 := by intro i _; simp [lane]
  have le : (xs.map twicePop).length * 16 ≤ 240 := by rw [List.length_map]; omega
  obtain ⟨hb, ht⟩ := forward _ 16 bound _ 0 zero (by omega)
  have before := (forward _ 16 bound _ 8 (pop x).1 (by omega)).2
  have after := (combine _ _ _ _ hb (pop x).1 (by omega)).2
  dsimp only
  constructor
  · rw [before, after, ht, show byteTotal 0 8 = 0 by rfl, Nat.zero_add, Nat.add_comm]
  · rw [after, paired_batch xs h, (pop x).2]

end Laser.Machine
