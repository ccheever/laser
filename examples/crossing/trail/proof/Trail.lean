-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Feed
import Transfer
namespace Trail.Feed
open ArmBlock Laser.Portable

-- @ref LLP 0049.017.011#checking-the-consumer-once
section BoundImage
theorem placedPair : placedEntries linkedEntries = true ∧ writer.apart reader :=
  ⟨by decide +kernel,roles.2.2.1⟩
end BoundImage

-- A call pair in one linked image. The writer and reader share
-- the edited storage and get separate return slots. The connection
-- between the ABI states is explicit, outside both functions.
theorem pair (ep : Epilogue) {a : Views} {e : Env} {s : State} {n q : Nat}
    (ok : args a e s) (used : W (s.r 4) = n) (slot : Slot e)
    (loan : Loans a e) (second : ConsumerSlot a e q) (mem : accessible a e.read n) :
    placedEntries linkedEntries = true ∧ writer.apart reader ∧
    ∃ b w i j, b ≤ budget a 0 + 3 ∧ i ≤ a.len ∧
      agrees ep e s b w (pack i j) ∧ Wide.inside a.ptr a.cap w = true ∧
      accessible a (Edit.replay e w).read j ∧ consumed a e w i j q := by
  obtain ⟨b,w,i,j,cost,le,both,inside,ready⟩ := valid ep ok used slot loan mem
  exact ⟨placedPair.1,placedPair.2,b,w,i,j,cost,le,both,inside,ready,
    transfer slot inside loan second le ready⟩

-- An invalid call needs no readable input. The caller keeps both
-- code bodies and any memory disjoint from the designated error slot.
def intactExcept (e : Env) (size : Nat) (m : Memory) :=
  ∀ p, (p < e.output ∨ e.output+size ≤ p ∨ (p%4 = 0 ∧ ¬ offCode p 4)) →
    m p = e.read p

theorem feedInvalid (ep : Epilogue) {a : Views} {e : Env} {s : State} {n : Nat}
    (ok : args a e s) (used : W (s.r 4) = n) (slot : Slot e)
    (bad : a.cap > 1048576 ∨ n > a.cap) :
    agrees ep e s 2 [] 18446744073709551615 ∧
    let m := (Wide.publish e 18446744073709551615).read
    m e.output = some 4294967295 ∧ m (e.output+4) = some 4294967295 ∧
      intactExcept e 8 m := by
  have cells := Wide.cells e 18446744073709551615
  refine ⟨reject ep ok used slot bad,cells.1,cells.2,?_⟩
  intro p outside
  have text := slot.text
  have align := slot.align
  unfold offCode at outside text
  exact Wide.untouched e _ p (by omega)

theorem fareInvalid {c p n : Nat} {s : State} {e : Env}
    (ok : Fare.clean e s) (atImage : e.origin = reader.origin)
    (slot : Edit.Slot e []) (text : offCode e.output 4) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n)
    (bad : c > 1048576 ∨ n > c) :
    intactExcept e 4 (update e.read e.output 4294967295) ∧
    update e.read e.output 4294967295 e.output = some 4294967295 ∧
    run e.read (3*n+5) (initial s.r reader.source.params 0) reader.source.body =
        .value 4294967295 ∧
    ∃ k t, Edit.Runs reader.words e 0 s [] k t ∧ fetch reader.words k = some .ret ∧
      t.r 0 = 0 ∧ t.result = some 4294967295 ∧ reader.frame.kept s t := by
  have free : Fare.storage e p c n (fun _ => 0) := by intro _ _; omega
  have hit := (Fare.agrees ok atImage slot src len used free).2.2
  refine ⟨?_,by simp [update],?_⟩
  · intro q outside
    have ne : q ≠ e.output := by
      intro eq
      subst q
      simp [text] at outside
      omega
    simp [update,ne]
  · simpa only [Fare.answer,ite_eq_left bad] using hit

#print axioms fareInvalid
#print axioms pair
#print axioms feedInvalid
end Trail.Feed
