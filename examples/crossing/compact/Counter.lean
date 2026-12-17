-- @ref LLP 0049.007#candidate-changes — two independent failure modes.
open Laser.Values Arm
example (s : K.State) : K.add32 1 (K.lit (2^32-1)) (K.lit 1) s = .trap := by rfl
example (s : K.State) : K.widen (K.lit (2^32+7)) s = word 7 := by
  change ((word (2^32+7)).setWidth 32).setWidth 64 = word 7
  decide +kernel
example : decodeAt 0 0x913ffc41 = some (.addImm 1 2 4095) := by decide +kernel
example : decodeAt 0 0x91000000 = some (.addImm 0 0 0) := by decide +kernel
example (s : K.State) : K.add32 1 (K.lit (2^32-2)) (K.lit 1) s =
    .more (s.set 1 (word (2^32-1))) := by rfl
example (s : K.State) : K.add32 1 (K.lit (2^32-1)) (K.lit (2^32-1)) s = .trap := by
  unfold K.add32 K.lit
  exact ite_eq_right (by decide +kernel)
example (s : State) (permit : Access) (hx : s.x 2 = word (2^64-1)) :
    let t := (step permit 0 s (.addImm 0 2 1)).2
    t.x 0 = 0 ∧ (step permit 1 t (.cond true 9)).1 =
      (step permit 1 s (.cond true 9)).1 := by
  simp only [step,State.set,put,hx,ite_true]
  exact ⟨by decide +kernel,trivial⟩
example : [0x91800400,0x91c00400,0x91000600,0x91000410,0x91400400,0xb1000400,0x11000400,0x910007e0,0x9100041f].all
    (fun w => (decodeAt 0 w).isNone) := by decide +kernel

-- A surviving word at address zero. The first store is correct, but
-- an ADD #2 at the actual helper site returns two for one survivor.
set_option maxRecDepth 8000
set_option maxHeartbeats 3000000
theorem wrongCount : ¬ Direct.AllInputs := by
  let a : Args := fun _ => ⟨0,1,0⟩
  let h : Heap := ⟨fun _ => 7,[]⟩
  have ok : inputs Direct.trial.modes .all a := by
    refine ⟨fun _ _ => ?_,by simp⟩
    simp [a,Arg.valid,Arg.addr]
  have diff : Refute.both Direct.trial a h (fun _ => 0) =
      (some (1,[(0,7)]),some (2,[(0,7)])) := by
    unfold a h
    decide +kernel
  rintro ⟨_,ops,decoded,all⟩
  have eq := Refute.projects _ _ _ _ _ _ _ (all _ ok h (fun _ => 0) false)
  unfold Refute.both at diff
  rw [decoded] at diff
  simp only [Option.bind_eq_bind,Option.bind_some] at diff
  rw [eq] at diff
  have impossible : (1 : Word) = 2 :=
    congrArg Prod.fst (Option.some.inj ((congrArg Prod.fst diff).symm.trans
      (congrArg Prod.snd diff)))
  contradiction
#print axioms wrongCount
