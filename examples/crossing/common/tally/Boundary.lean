-- @ref LLP 0049.017.014#grouped-updates
import Chain

namespace Envelope

theorem Part.unique {xs i n a b x y}
    (p : Part xs i n a b) (q : Part xs i n x y) : a = x ∧ b = y := by
  obtain ⟨u,hu,lo⟩ := p.bottom
  obtain ⟨v,hv,hi⟩ := p.top
  obtain ⟨j,hj,left⟩ := q.bottom
  obtain ⟨k,hk,right⟩ := q.top
  constructor
  · apply BitVec.le_antisymm
    · rw [left];exact (p.between j hj).1
    · rw [lo];exact (q.between u hu).1
  · apply BitVec.le_antisymm
    · rw [hi];exact (q.between v hv).2
    · rw [right];exact (p.between k hk).2
end Envelope

namespace Chain
open Route Lap Rows Groups Choice

theorem remaining {g : Program} (checked : Checked g) {r m q}
    (ok : Slot.Transport (entry g r) m q) (range : Narrow r m) :
    Flow.Open g.update (Stack.pushed q) m := by
  have size : low (q 1) = low (r 2) := ok.split.size.trans (Calls.low_low _)
  have start : q 0 = r 0 := ok.split.ptr
  obtain ⟨large,lo,hi,part,lt,span⟩ := range
  rw [← size] at large
  obtain ⟨same,bound⟩ := (Choice.received ok).bounds large
  rw [size,start] at same
  obtain ⟨rfl,rfl⟩ := same.unique part
  rw [Slot.sub (Calls.low_low (q 5)) (Calls.low_low (q 4))] at span
  refine ⟨⟨large,lt,span⟩,?_⟩
  rw [checked.steps.cases.choose,decision]
  let t := Stack.pushed q
  have high : ¬low (t 1) < 64 := Nat.not_lt.mpr large
  have neq : low (t 5) ≠ low (t 4) := Ne.symm (BitVec.ne_of_lt lt)
  have tiny : ¬3 < low (Choice.compare t 8) := by
    rw [show low (Choice.compare t 8) = low (q 5-q 4) from Calls.low_low _]
    exact BitVec.not_lt.mpr span
  rw [ite_eq_right high,ite_eq_left (show low (t 5) < low (t 3) from bound)]
  dsimp only
  rw [ite_eq_right neq,ite_eq_left (show low (t 4) < low (t 5) from lt),ite_eq_right tiny]

theorem exclusive {a setup tail q m t final pc}
    (stop : Flow.Open a q m) : ¬ Flow.Full a setup tail q m t final pc := by
  have different {i s} (h : dispatch a q m = jump a i s m)
      (neq : BitVec.ofNat 64 (4*22) ≠ BitVec.ofNat 64 (4*i)) : False := by
    rw [stop.2] at h
    have e := (Lap.Outcome.done.inj (Option.some.inj h)).2.1
    simp only [Image.pc,BitVec.ofNat_add] at e
    apply neq
    have cancel := congrArg (fun x => x - BitVec.ofNat 64 a.base) e
    simpa only [BitVec.add_comm (BitVec.ofNat 64 a.base),BitVec.add_sub_cancel] using cancel
  rintro ⟨path,_,_⟩
  cases path with
  | empty h | uniform h _ _ | small h _ | many h _ _ => exact different h (by decide)

theorem boundary {g : Program} (checked : Checked g) {r m q}
    (ok : Slot.Transport (entry g r) m q) :
    (Narrow r m ↔ Flow.Open g.update (Stack.pushed q) m) ∧
    (Narrow r m → ∀ mem, ¬ Complete g r q m mem) := by
  refine ⟨⟨remaining checked ok,fun h => narrow ok h.1⟩,?_⟩
  rintro range mem ⟨_,_,_,full,_⟩
  exact exclusive (remaining checked ok range) full

end Chain
