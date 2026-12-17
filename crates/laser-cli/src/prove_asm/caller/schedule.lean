
-- @ref LLP 0049.012.008#revision — any number of whole groups
-- followed by a scalar remainder. Observe each logical attempt,
-- including the exit guard, or exhaustion before the next attempt.
namespace Schedule

variable {S R : Type}

structure Watch (S R : Type) where
  exhausted : S → R
  failed : S → R
  exited : S → R
  visit : S → R → R

variable (step : S → Option (Option S)) (watch : Watch S R)

def single : Nat → S → R
  | 0, s => watch.exhausted s
  | fuel+1, s => watch.visit s (match step s with
    | none => watch.failed s
    | some none => watch.exited s
    | some (some t) => single fuel t)

def chunk (next : Nat → S → R) : Nat → Nat → S → R
  | 0, fuel, s => next fuel s
  | _+1, 0, s => watch.exhausted s
  | n+1, fuel+1, s => watch.visit s (match step s with
    | none => watch.failed s
    | some none => watch.exited s
    | some (some t) => chunk next n fuel t)

theorem prefix_eq (width : Nat) :
    chunk step watch (single step watch) width = single step watch := by
  induction width with
  | zero => rfl
  | succ n ih =>
    funext fuel s
    cases fuel <;> simp only [chunk, single, ih]

def batches (width : Nat) : Nat → Nat → S → R
  | 0 => single step watch
  | g+1 => chunk step watch (batches width g) width

theorem trace (width groups : Nat) :
    batches step watch width groups = single step watch := by
  induction groups with
  | zero => rfl
  | succ g ih => rw [batches, ih, prefix_eq]

def result : Watch S (Option S) :=
  ⟨fun _ => none, fun _ => none, some, fun _ r => r⟩

def grouped (width groups : Nat) (turn : S → Option (Option S)) :=
  batches turn result width groups

theorem exact_loop (width groups : Nat) :
    grouped width groups step = iterate step := by
  rw [grouped, trace]
  funext fuel s
  induction fuel generalizing s with
  | zero => rfl
  | succ n ih =>
    cases h : step s with
    | none => simp [single, result, h, iterate]
    | some next =>
      cases next with
      | none => simp [single, h, iterate, result]
      | some t => rw [single, iterate, h]; exact ih t

end Schedule

-- Every offset assigned to a complete group passes the same guard.
-- In particular the last cursor increment cannot overflow.
theorem Schedule.fits (i stop stride width j : Nat)
    (positive : 0 < stride) (small : stop < 2^32)
    (slot : j < ((stop - i) / (width * stride)) * width) :
    i + j * stride ≤ stop ∧ stride ≤ stop - (i + j * stride) ∧
    i + j * stride + stride < 2^32 := by
  have before := Nat.div_mul_le_self (stop - i) (width * stride)
  have le := Nat.mul_le_mul_right stride slot
  change (j+1)*stride ≤ _ at le
  rw [Nat.mul_assoc, Nat.add_mul, Nat.one_mul] at le
  omega
