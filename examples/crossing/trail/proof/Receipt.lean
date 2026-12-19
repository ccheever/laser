-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedResult
namespace Trail.Feed
open ArmBlock Laser.Portable

-- The caller supplies a second result slot. No scratch conversion
-- or hidden invariant about the IDs is required.
structure ConsumerSlot (a : Views) (e : Env) (q : Nat) : Prop where
  align : q%4 = 0
  fits : q+4 ≤ 18446744073709551616
  text : offCode q 4
  data : 0 < a.cap → a.ptr+4*a.cap ≤ q ∨ q+4 ≤ a.ptr
  input : 0 < a.len → a.src+4*a.len ≤ q ∨ q+4 ≤ a.src
  other : e.output+8 ≤ q ∨ q+4 ≤ e.output

def publishedEnv (e : Env) (w : Writes) (i n q : Nat) : Env :=
  ⟨reader.origin,(Wide.publish (Edit.replay e w) (pack i n)).read,q⟩

-- Model publishing the reader's result event in its four-byte slot.
-- Retain both halves of the writer's result until the caller releases
-- them. This is one caller policy, stronger than single-call validity.
def receipt (e : Env) (w : Writes) (i n q price : Nat) :=
  update (publishedEnv e w i n q).read q price

def stored (a : Views) (e : Env) (w : Writes) (i n q price : Nat) :=
  let m := receipt e w i n q price
  m q = some price ∧ m e.output = some n ∧ m (e.output+4) = some i ∧
  (∀ j, j < a.cap → let p := a.ptr+4*j
    m p = (lastAt p w).or (e.read p)) ∧
  (∀ j, j < a.len → m (a.src+4*j) = e.read (a.src+4*j)) ∧
  (∀ p, (p < a.ptr ∨ a.ptr+4*a.cap ≤ p) → (p < e.output ∨ e.output+8 ≤ p) →
    p ≠ q → m p = e.read p) ∧
  (∀ p, ¬ offCode p 4 → p%4 = 0 → m p = e.read p)

theorem preserve {a : Views} {e : Env} {w : Writes} {i n q : Nat}
    (slot : Slot e) (loan : Loans a e) (second : ConsumerSlot a e q)
    (inside : Wide.inside a.ptr a.cap w = true)
    (low : (publishedEnv e w i n q).read e.output = some n)
    (high : (publishedEnv e w i n q).read (e.output+4) = some i) (price : Nat) :
    stored a e w i n q price := by
  have other := second.other
  have away (p : Nat) (dis : p < e.output ∨ e.output+8 ≤ p) (ne : p ≠ q) :
      receipt e w i n q price p = applyWrites e.read w p := by
    simp only [receipt,update,ite_eq_right ne]
    exact Wide.untouched (Edit.replay e w) (pack i n) _ dis
  refine ⟨by simp [receipt,update],?_,?_,?_,?_,?_,?_⟩
  · simpa only [receipt,update,ite_eq_right (show e.output ≠ q by omega)] using low
  · simpa only [receipt,update,ite_eq_right (show e.output+4 ≠ q by omega)] using high
  · intro j hj
    have := loan.data (by omega)
    have free := second.data (by omega)
    dsimp
    rw [away _ (by omega) (by omega),lastAppend]
    cases lastAt (a.ptr+4*j) w <;> rfl
  · intro j hj
    have := loan.input (by omega)
    have free := second.input (by omega)
    have apart := loan.apart
    rw [away _ (by omega) (by omega),confinement inside _ 0 (by omega)]
  · intro p outside dis ne
    rw [away p dis ne,confinement inside p 0 outside]
  · intro p atCode aligned
    have buf := loan.text
    have result := slot.text
    have charge := second.text
    have base := loan.buf
    have align := slot.align
    unfold offCode at atCode buf result charge
    have dis : p < e.output ∨ e.output+8 ≤ p := by omega
    have ne : p ≠ q := by omega
    rw [away _ dis ne,confinement inside _ 0]
    by_cases pos : 0 < a.cap
    · have := buf pos
      have := (base pos).1
      omega
    omega

#print axioms preserve
end Trail.Feed
