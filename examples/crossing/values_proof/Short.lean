namespace Short
open Laser.Values

-- Left has one word, right has none. This image loses the length test.
-- The unrestricted claim fails even ignoring the invalid read.
theorem needsPremise : ¬ Direct.AllInputs :=
  Refute.separates Direct.trial 0 0 (by decide) (1,[]) (0,[]) (by decide +kernel) (by decide)

def split (v : Arg) (k : Nat) : Args := fun i =>
  ⟨if i = 0 then v.base else v.addr k, min k (v.len - k), 0⟩

-- Only the arithmetic of the caller. Both prefixes are in the parent
-- and even a zero-length prefix can share its endpoint with its sibling.
theorem partition (v : Arg) (k : Nat) (valid : v.valid) (cut : k ≤ v.len) :
    let a := split v k
    inputs [.edit,.edit] .equal a ∧
      (a 0).base = v.base ∧ (a 0).addr (a 0).len ≤ (a 1).base ∧
      (a 1).addr (a 1).len ≤ v.addr v.len := by
  simp [split, inputs, Arg.valid, Arg.addr] at *
  refine ⟨?_, by omega⟩
  intro i _
  split <;> omega

end Short
