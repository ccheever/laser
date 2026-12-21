-- @ref LLP 0049.017.014#chunk-contracts
import Twin
import LinkedReceipt

-- The active, equal-length prefixes constitute the published value.
-- Spare private capacity can differ between the two destinations.
def DeliveryLaw.active (n : Nat) (draft : Publication.Pair) : Publication.Pair :=
  ⟨draft.incoming.extract 0 (32*n),draft.across.extract 0 (32*n)⟩

-- Check the actual return at both boundaries, including when the
-- destination for the second result still contains the first success.
namespace Attempt
open Staging Octets Route LaserP.Settlement
set_option maxHeartbeats 1200000

def call (a : Image) (s : State) (v : View) : Option View := do
  let (t,pc,w) ← Staging.run a 0 (budget s 0) s v
  if pc = s.r 30 ∧ t.r 0 = 0 ∧ get8 w.mem (s.r 4) = 1 then some w else none

def both (a b : Image) (x y : State) (v : View) :=
  (call a x v).bind (call b y)

def proposal (a b : Image) (x y : State) (v : View) (old : Publication.Pair) (n : Nat) :=
  (both a b x y v).map fun w => DeliveryLaw.active n (Twin.readBack x y old w)

def commit (check : Check) (slot : Slot) (offer : Publication.Pair → Reply) :
    Option Publication.Pair → Slot
  | none => slot
  | some pair => release check slot (offer pair)

variable {a b : Image} {x y : State} {v : View}

theorem outcome (law : Laws a) (s : State) (w : View) (room : (s.r 4).toNat + 8 < 2^64) :
    call a s w = if count (s.r 1) ≤ count (s.r 3) ∧ count (s.r 1)%2 = 0 then
      some (output a s w) else none := by
  have h := full law s w 0
  split at h <;> rename_i accepted
  · obtain ⟨t,eq,z,_⟩ := h
    rw [ite_eq_left accepted]
    simp [call,eq,output,z,answer _ _ room]
  obtain ⟨t,eq,z,_⟩ := h
  rw [ite_eq_right accepted]
  simp [call,eq,z,answer _ _ room]

-- A rejected call has exactly one write. Every retained byte outside
-- the writable reply survives, including both sources and destinations.
def Refusal (a : Image) (x : State) (v : View) :=
  let stopped := write (x.r 4) 0 v
  (∀ k, Staging.Result a x v 0 (Staging.run a 0 (budget x k) x v)) ∧
    Limits x v stopped 0 ∧ get8 stopped.mem (x.r 4) = 0 ∧
    ∀ i, (i < (x.r 4).toNat ∨ (x.r 4).toNat+8 ≤ i) → stopped.mem i = v.mem i

theorem stopped {s d} (one : Laws a) (storage : Storage x v s d) (bad : ¬ accepts x) :
    Refusal a x v := by
  refine ⟨fun k => ?_,?_,answer _ _ storage.reply,?_⟩
  · have h := full one x v k
    unfold accepts at bad
    rwa [ite_eq_right bad] at h
  · refine ⟨[.write8 (x.r 4).toNat],rfl,?_⟩
    intro e mem
    rcases List.mem_singleton.mp mem with rfl
    exact ⟨storage.aligned.2.2,.inr ⟨Nat.le_refl _,Nat.le_refl _⟩⟩
  intro i out
  exact left _ _ _ (Nat.le_of_lt storage.reply) out

-- The first success may have been consumed already. In that case
-- the second refusal is evaluated on the resulting memory.
def Stopped (a b : Image) (x y : State) (v : View) (src old : Publication.Pair) :=
  Refusal a x v ∨
    (Delivered a x v src.incoming.size old.incoming (output a x v)
        (install src.incoming old.incoming) ∧ Refusal b y (output a x v))

theorem refused {src old} (one : Laws a) (two : Laws b)
    (h : Twin.Loan x y v src old) (bad : ¬(accepts x ∧ accepts y)) :
    both a b x y v = none ∧ Stopped a b x y v src old := by
  rw [both,outcome one _ _ h.first.reply]
  split
  · rename_i ok
    have no : ¬ accepts y := fun yes => bad ⟨ok,yes⟩
    have g : Grant x v src.incoming old.incoming := ⟨h.first,ok⟩
    have storage : Storage y (output a x v) src.across old.across := by
      refine {h.second with source := ?_,dest := ?_}
      · intro i hi
        rw [Twin.away a g h.input hi,h.second.source _ hi]
      intro i hi
      rw [Twin.away a g h.dest hi,h.second.dest _ hi]
    refine ⟨?_,.inr ⟨delivered one g,stopped two storage no⟩⟩
    unfold accepts at no
    rw [Option.bind_some,outcome two _ _ h.second.reply,ite_eq_right no]
  next no => exact ⟨rfl,.inl (stopped one h.first no)⟩

-- Equality before judgment is stronger than equality of the visible
-- slots. Even a duplicate and a refusal would leave the same slot.
theorem sameProposal {src old n} (one : Laws a) (two : Laws b)
    (h : Twin.Ready x y v src old)
    (left : src.incoming.size = 32*n) (right : src.across.size = 32*n) :
    proposal a b x y v old n = some src := by
  have step := Twin.staged a b h
  obtain ⟨_,_,inc,aft,_⟩ := Publication.installed src old ⟨h.first.span.2,h.second.span.2⟩
  rw [left] at inc
  rw [right] at aft
  have ok₁ := h.first.length
  have ok₂ := h.second.length
  unfold accepts at ok₁ ok₂
  rw [proposal,both,outcome one _ _ h.first.reply,ite_eq_left ok₁,Option.bind_some,
    outcome two _ _ h.second.reply,ite_eq_left ok₂,Option.map_some]
  unfold Twin.copiedPair at step
  rw [step,DeliveryLaw.active,inc,aft]

end Attempt
