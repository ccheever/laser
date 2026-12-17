-- @ref LLP 0049.005#results — the original full private listing
-- can read a valid left element when the right length is zero.
theorem oldReads : ¬ Guard.emptyEntry Direct.trial := by
  intro h
  have stop := h (Refute.args 0) (Refute.mem 0) (fun _ => 0) false
    (by unfold Arg.valid; decide +kernel) (by unfold Arg.valid; decide +kernel) (.inr rfl)
  generalize e : image Direct.trial = ops at stop
  cbv at e
  rw [←e] at stop
  simp [initial,Direct.trial,meets,load,step,State.set,put,Refute.args,narrow,word] at stop
#print axioms oldReads
