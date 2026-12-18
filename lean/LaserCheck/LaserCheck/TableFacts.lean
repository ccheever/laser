import LaserCheck.EditOutcome

-- @ref LLP 0049.015.000#revision — the proof works for any table and
-- index, even if the instruction overwrites either of them.
namespace Laser.Edit.Arm

private theorem packed (a b c d : Word) (j : Nat) (hj : j < 4) :
    ((((a &&& (255 : Word)) ||| ((b &&& 255) <<< 8) ||| ((c &&& 255) <<< 16) |||
      ((d &&& 255) <<< 24)) >>> (8*j)) &&& 255) =
      (match j with | 0 => a | 1 => b | 2 => c | _ => d) &&& 255 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  match j with
  | 0 | 1 | 2 | 3 =>
    match i with
    | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 => simp
    | _+32 => omega
  | _+4 => omega

theorem tableLane (q : Nat → Q) (d a idx n : Nat) (full keep : Bool)
    (i : Nat) (hi : i < 16) :
    (table q d a idx n full keep).byte i = tableByte q d a idx n full keep i := by
  let f := tableByte q d a idx n full keep
  have small (j : Nat) : f j &&& 255 = f j := by
    unfold f tableByte
    dsimp only
    split
    · simp
    split
    · simp [Q.byte,BitVec.and_assoc]
    split <;> simp [Q.byte,BitVec.and_assoc]
  have one (k j : Nat) (hj : j < 4) :
      (((f k ||| (f (k+1) <<< 8) ||| (f (k+2) <<< 16) ||| (f (k+3) <<< 24))
        >>> (8*j)) &&& 255) = f (k+j) := by
    have h := packed (f k) (f (k+1)) (f (k+2)) (f (k+3)) j hj
    simp only [small] at h
    rw [h]
    match j with
    | 0 | 1 | 2 | 3 => exact small _
    | _+4 => omega
  match i with
  | 0 => exact one 0 0 (by decide)
  | 1 => exact one 0 1 (by decide)
  | 2 => exact one 0 2 (by decide)
  | 3 => exact one 0 3 (by decide)
  | 4 => exact one 4 0 (by decide)
  | 5 => exact one 4 1 (by decide)
  | 6 => exact one 4 2 (by decide)
  | 7 => exact one 4 3 (by decide)
  | 8 => exact one 8 0 (by decide)
  | 9 => exact one 8 1 (by decide)
  | 10 => exact one 8 2 (by decide)
  | 11 => exact one 8 3 (by decide)
  | 12 => exact one 12 0 (by decide)
  | 13 => exact one 12 1 (by decide)
  | 14 => exact one 12 2 (by decide)
  | 15 => exact one 12 3 (by decide)
  | _+16 => omega

-- A proven in-range index turns either policy into the same route.
theorem tableHit (q : Nat → Q) (d a idx n : Nat) (full keep : Bool)
    (i k : Nat) (active : i < if full then 16 else 8)
    (index : ((q idx).byte i).toNat = k) (hit : k < 16*n) :
    (table q d a idx n full keep).byte i = (q ((a+k/16)%32)).byte (k%16) := by
  rw [tableLane _ _ _ _ _ _ _ _ (by split at active <;> omega)]
  unfold tableByte
  rw [index]
  cases full
  · simp at active
    simp [hit,show ¬i ≥ 8 from by omega]
  · simp [hit]

theorem tableMiss (q : Nat → Q) (d a idx n : Nat) (full keep : Bool)
    (i : Nat) (active : i < if full then 16 else 8)
    (miss : 16*n ≤ ((q idx).byte i).toNat) :
    (table q d a idx n full keep).byte i = if keep then (q d).byte i else 0 := by
  rw [tableLane _ _ _ _ _ _ _ _ (by split at active <;> omega)]
  unfold tableByte
  dsimp only
  rw [ite_eq_right (Nat.not_lt_of_le miss)]
  cases full
  · simp at active
    simp [show ¬i ≥ 8 from by omega]
  · simp

theorem tableUpper (q : Nat → Q) (d a idx n : Nat) (keep : Bool)
    (i : Nat) (lo : 8 ≤ i) (hi : i < 16) :
    (table q d a idx n false keep).byte i = 0 := by
  rw [tableLane _ _ _ _ _ _ _ _ hi]
  simp [tableByte,lo]

theorem tablePreserves (s : State) (d a idx n : Nat) (full keep : Bool)
    (r : Nat) (h : r ≠ d) :
    (s.put d (table s.q d a idx n full keep)).q r = s.q r := by
  simp [State.put,h]

end Laser.Edit.Arm
