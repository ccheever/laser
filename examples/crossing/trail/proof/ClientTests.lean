-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Trail
import TransferTests
namespace Trail.Feed.Tests
open ArmBlock Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

section Contract
-- A check on the conclusion of the universal theorem itself. Identify
-- its witnesses from the portable result at a common fuel allowance.
theorem identifies {a b : Writes} {x y : Nat}
    (h : prependWrites a (.value x) = prependWrites b (.value y)) :
    a = b ∧ x = y := by
  induction a generalizing b with
  | nil => cases b with
    | nil => exact ⟨rfl,Outcome.value.inj h⟩
    | cons p _ => cases p; contradiction
  | cons p _ ih =>
    cases p
    cases b with
    | nil => contradiction
    | cons q _ =>
      cases q
      simp only [prependWrites,Outcome.wrote.injEq] at h
      obtain ⟨rfl,rfl,e⟩ := h
      obtain ⟨rfl,rfl⟩ := ih e
      exact ⟨rfl,rfl⟩

end Contract

theorem receipt27 :
    stored views env log 5 3 12304 27 ∧
    ∃ k t, Edit.Runs reader.words fareEnv 0 fareArgs [] k t ∧
      fetch reader.words k = some .ret ∧ t.r 0 = 0 ∧ t.result = some 27 ∧
      reader.frame.kept fareArgs t ∧ delivered fareEnv t = receipt env log 5 3 12304 27 := by
  have slot : Slot env := by constructor <;> first | decide +kernel | unfold offCode; decide +kernel
  have other : ConsumerSlot views env 12304 := by constructor <;> first | decide +kernel | unfold offCode; decide +kernel
  have mem : accessible views env.read 0 := by
    refine ⟨⟨by decide,by decide,?_⟩,by decide,by decide,?_⟩
    · intro j hj
      change j < 6 at hj
      have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 := by omega
      rcases this with rfl|rfl|rfl|rfl|rfl|rfl <;> exact ⟨_,rfl⟩
    · intro j hj; omega
  obtain ⟨_,_,b,w,i,j,_,le,both,_,readable,call⟩ :=
    pair ordinaryExit (s:=Trail.args) (by unfold Feed.args; decide +kernel) (by decide +kernel)
      slot withLoan other mem
  have equal := both.2.2.2.2.2.1 160
  rw [Nat.add_comm, sample.2.2.2.2.2.1 b] at equal
  obtain ⟨rfl,packed⟩ := identifies equal
  have small : j ≤ 3 := readable.2.2.1
  change pack 5 3 = pack i j at packed
  unfold pack at packed
  have hi : i = 5 := by omega
  have lo : j = 3 := by omega
  subst i j
  obtain ⟨_,_,_,xs,pre,_,saved,readerCall⟩ := call
  have v0 : xs 0 = 8 := Option.some.inj (pre 0 (by decide)).symm
  have v1 : xs 1 = 9 := Option.some.inj (pre 1 (by decide)).symm
  have v2 : xs 2 = 7 := Option.some.inj (pre 2 (by decide)).symm
  have price : Fare.total xs 3 = 27 := by simp [Fare.total,v0,v1,v2,word]
  have used : uses views fareEnv.read 12288 12304 fareArgs := by
    unfold uses; decide +kernel
  have run := (readerCall fareArgs used).2.2.2
  rw [price] at run saved
  exact ⟨saved,run⟩

-- Disallow overwriting either publication word, even after loading
-- the count. This client retains the receipt after both calls.
example : ¬ ConsumerSlot views env 12288 :=
  fun h => (by decide +kernel : ¬ (12288+8 ≤ 12288 ∨ 12288+4 ≤ 12288)) h.other

example : ¬ ConsumerSlot views env 12292 :=
  fun h => (by decide +kernel : ¬ (12288+8 ≤ 12292 ∨ 12292+4 ≤ 12288)) h.other

-- A first append stops on empty storage, without a read of the trail.
def empty := { Trail.args with r := fun j => if j = 3 then 0 else Trail.args.r j }
example : Wide.checkWith (fun _ => true) writer.words (pack 0 0) [] env 0 empty [] = true :=
  by decide +kernel

-- Full storage permits a removal, including when the removed slots
-- must still be present in storage.
example : Wide.checkWith (fun _ => true) writer.words (pack 2 1) []
    resumeEnv 0 resumeArgs [] = true := resumeMachine

#print axioms receipt27
end Trail.Feed.Tests
