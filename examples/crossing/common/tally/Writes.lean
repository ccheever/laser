-- @ref LLP 0049.017.014#one-memory-at-validation
import Regions

namespace Writes
open Route Lap Slot Regions

-- The footprint is a list of cell starts in reverse order. A u64
-- operation has the same footprint as two adjacent u32 operations.
def Outside (allowed : Word → Prop) (before after : Memory) :=
  ∀ a, ¬ allowed a → after a = before a

def Sound (m : Memory) (l : Memory × Cells) :=
  Outside (fun a => a ∈ l.2) m l.1

theorem one {m l} (old : Sound m l) (a v : Word) :
    Sound m (put l.1 a v,a::l.2) := by
  intro x miss
  simp only [List.mem_cons,not_or] at miss
  exact (Lap.frame _ _ _ _ miss.1).trans (old x miss.2)

theorem two {m l} (old : Sound m l) (a v : Word) :
    Sound m (put64 l.1 a v,(a+4)::a::l.2) :=
  one (one old a (low v)) (a+4) (low (v >>> 32))

def Preserved (m : Memory) (answer : Option Output) :=
  ∀ out, answer = some out → Sound m (out.stack,out.writes)

theorem absent {m} : Preserved m none := by intro _ h;cases h

-- An explicit return is the only successful endpoint in this policy.
-- It disallows calls and reads. No branch shape or fixed loop depth.
set_option maxHeartbeats 500000 in
theorem logged (code : Code) (n : Nat) (pc : Int) (r : State)
    {m : Memory} (l : Memory × Cells) (old : Sound m l) :
    Preserved m (execute code Slot.writePolicy n pc r l) := by
  induction n generalizing pc r l with
  | zero => exact absent
  | succ n ih =>
    rw [execute]
    split
    · exact absent
    split
    · exact absent
    generalize (code.lookup pc.toNat).bind (Slot.writePolicy.fetch pc.toNat) = found
    cases found with
    | none => exact absent
    | some op =>
      cases op <;> try dsimp only [byZero]
      all_goals try exact ih _ _ _ old
      all_goals try exact absent
      all_goals try
        (repeat' first | exact absent | exact ih _ _ _ old | split)
        done
      case ret a =>
        intro out h
        change some (Output.mk r.r (r.r a) l.1 l.2) = some out at h
        cases h
        exact old
      case store32 d a i | storeOffset d a i => exact ih _ _ _ (one old _ _)
      case storePair wide =>
        cases wide
        · exact ih _ _ _ (one (one old _ _) _ _)
        · exact ih _ _ _ (two (two old _ _) _ _)
      case pairD pop =>
        cases pop
        · exact ih _ _ _ (two (two old _ _) _ _)
        · exact absent
      case slot read =>
        cases read
        · exact ih _ _ _ (two old _ _)
        · exact absent

theorem outside {code n pc r m out}
    (run : execute code Slot.writePolicy n pc r (m,[]) = some out) :
    Outside (fun a => a ∈ out.writes) m out.stack :=
  logged code n pc r (m:=m) (m,[]) (fun _ _ => rfl) out run

theorem Outside.trans {f m n p} (left : Outside f m n) (right : Outside f n p) :
    Outside f m p := fun a h => (right a h).trans (left a h)

theorem Outside.widen {f g : Word → Prop} {m n} (h : Outside f m n)
    (sub : ∀ a, f a → g a) : Outside g m n := fun a miss => h a (fun ha => miss (sub a ha))

theorem Outside.install {s m n} (h : Outside (Range.has s) m n) :
    overlay s n m = n := by
  funext a
  unfold overlay
  split
  · rfl
  next miss => exact (h a miss).symm

theorem Outside.separate {s t : Range} {m n} (h : Outside s.has m n)
    (apart : s.away t) {a} (inside : t.has a) : n a = m a :=
  h a (fun hit => exclude apart hit inside)

end Writes
