-- Concatenate after the emitted lookup question and the shared table facts.
-- @ref LLP 0049.015.000#revision — derive the mask and consume it
-- across two loads and four in-place shuffles.
namespace Direct
open Laser.Edit Laser.Edit.Arm

def order : Q := ⟨0x05010400,0x07030602,0x0d090c08,0x0f0b0e0a⟩
def lane (i : Nat) := 8*(i/8) + i%8/2 + 4*(i%2)
private theorem permutation : ∀ i : Fin 16,
    (order.byte i.val).toNat = lane i.val ∧ lane i.val < 16 := by decide +kernel

private theorem reorder (q : Nat → Q) (d : Nat) (hd : d < 32) (h : q 16 = order)
    (i : Nat) (hi : i < 16) :
    (table q d d 16 1 true false).byte i = (q d).byte (lane i) := by
  obtain ⟨index,bound⟩ := permutation ⟨i,hi⟩
  have b : lane i < 16 := bound
  rw [tableHit _ _ _ _ _ _ _ _ (lane i) hi (by rw [h]; exact index) b]
  rw [Nat.mod_eq_of_lt b,Nat.div_eq_of_lt b,Nat.add_zero,Nat.mod_eq_of_lt hd]

private def packet (v : Views) (s : State) (ops : List Op) : Option State :=
  ops.foldlM (fun st op => (step trial.edit v 0 st op).map Prod.snd) s

private def segment (v : Views) (s : State) (start count : Nat) :=
  (decode ((trial.words.drop start).take count)).bind (packet v s)

private theorem buildMask (v : Views) (s : State) :
    ∃ t, segment v s 5 12 = some t ∧ t.q 16 = order ∧
      t.regs 0 = s.regs 0 ∧ t.regs 1 = s.regs 1 ∧ t.heap = s.heap := by
  have words : decode ((trial.words.drop 5).take 12) = some [
    .mov 5 1024,.mov 6 257,.shiftedAdd 7 5 6 0,.shiftedAdd 5 5 7 16,
    .shiftedAdd 6 6 6 16,.shiftedAdd 7 5 6 1,.shiftedAdd 5 5 7 32,
    .shiftedAdd 6 6 6 32,.shiftedAdd 6 5 6 3,.clear 16,
    .insert 16 5 false,.insert 16 6 true] := by decide +kernel
  unfold segment
  rw [words]
  exact ⟨_,rfl,rfl,rfl,rfl,rfl⟩

private theorem shuffle (v : Views) (s : State) (h : s.q 16 = order) :
    ∃ t, (decode ((trial.words.drop 19).take 4)).bind (packet v s) = some t ∧
      t.q 16 = order ∧
      ∀ d, d < 4 → ∀ i, i < 16 → (t.q d).byte i = (s.q d).byte (lane i) := by
  have words : decode ((trial.words.drop 19).take 4) =
      some ((List.range 4).map fun d => Op.table d d 16 1 true false) := by decide +kernel
  rw [words]
  let next := fun (s : State) (d : Nat) => s.put d (table s.q d d 16 1 true false)
  let t := next (next (next (next s 0) 1) 2) 3
  refine ⟨t,rfl,?_,?_⟩
  · exact h
  intro d hd i hi
  match d with
  | 0 => exact reorder s.q 0 (by decide) h i hi
  | 1 => exact reorder (next s 0).q 1 (by decide) h i hi
  | 2 => exact reorder (next (next s 0) 1).q 2 (by decide) h i hi
  | 3 => exact reorder (next (next (next s 0) 1) 2).q 3 (by decide) h i hi
  | _+4 => omega

theorem lookupOrder (v : Views) (s : State) (x y : Nat)
    (top : s.regs 0 = .ptr 0 x) (bottom : s.regs 1 = .ptr 1 y)
    (a : x+8 ≤ (v 0).len) (b : y+8 ≤ (v 1).len) :
    ∃ u w t, segment v s 5 12 = some u ∧ segment v u 17 2 = some w ∧
      segment v w 19 4 = some t ∧ t.q 16 = order ∧
      ∀ d, d < 4 → ∀ i, i < 16 →
        (t.q d).byte i = (fetch s.heap ((v (d/2)).base +
          (if d < 2 then x else y) + 4*(d%2))).byte (lane i) := by
  obtain ⟨u,setup,h,ht,hb,heap⟩ := buildMask v s
  let load := fun (t : State) (d j k : Nat) =>
    let p := (v j).base+k
    ((t.put d (fetch s.heap p)).put (d+1) (fetch s.heap (p+4))).set j (.ptr j (k+8))
  let w := load (load u 0 0 x) 2 1 y
  have pair : decode ((trial.words.drop 17).take 2) =
      some [.pair true 0 1 0,.pair true 2 3 1] := by decide +kernel
  have loads : segment v u 17 2 = some w := by
    unfold segment
    rw [pair]
    simp [packet,step,access,move,w,load,ht,hb,top,bottom,a,b,State.set,State.put,heap]
  obtain ⟨t,ops,mask,route⟩ := shuffle v w h
  refine ⟨u,w,t,setup,loads,ops,mask,?_⟩
  intro d hd i hi
  rw [route d hd i hi]
  match d with
  | 0 | 1 | 2 | 3 => rfl
  | _+4 => omega

#print axioms lookupOrder
end Direct
