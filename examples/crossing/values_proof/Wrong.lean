namespace Wrong
open Refute Laser.Values
set_option maxRecDepth 8000
set_option maxHeartbeats 5000000

-- Insert MOV X5, X6 before the XOR in the private routine. BL still
-- reaches the same word index. All original arithmetic survives.
def move : Problem :=
  { Direct.trial with words := Direct.trial.words.take 21 ++
      [0xaa0603e5] ++ Direct.trial.words.drop 21 }

theorem wrongMove : ¬ Claim move .all :=
  separates move 1 1 (by decide) (1,[(8,3),(0,11)]) (1,[(8,2),(0,10)])
    (by decide +kernel) (by decide)

def change (i w : Nat) : Problem :=
  { Direct.trial with words := Direct.trial.words.set i w }

theorem wrongSeed : ¬ Claim (change 0 0xd2800089) .all :=
  separates _ 1 1 (by decide) (1,[(8,3),(0,11)]) (1,[(8,4),(0,12)])
    (by decide +kernel) (by decide)

theorem wrongExit : ¬ Claim (change 8 0xb4000126) .all :=
  separates _ 1 0 (by decide) (0,[]) (1,[]) (by decide +kernel) (by decide)

def swapped (i j : Nat) : Problem :=
  let ws := Direct.trial.words
  { Direct.trial with words := (ws.set i (ws.getD j 0)).set j (ws.getD i 0) }

-- Same final buffer, different history.
theorem wrongOrder : ¬ Claim (swapped 12 13) .all :=
  separates _ 1 1 (by decide) (1,[(8,3),(0,11)]) (1,[(0,11),(8,3)])
    (by decide +kernel) (by decide)

-- Both SUBS execute. The last now tests the wrong remaining length.
theorem wrongFlags : ¬ Claim (swapped 14 15) .all :=
  separates _ 2 1 (by decide) (1,[(8,3),(0,11)]) (0,[(8,3),(0,11)])
    (by decide +kernel) (by decide)

theorem wrongOutput : ¬ Claim {Direct.trial with output := 9} .all :=
  separates _ 1 1 (by decide) (1,[(8,3),(0,11)]) (3,[(8,3),(0,11)])
    (by decide +kernel) (by decide)

theorem noDup :
    {Direct.trial with entry := [(0,.base 0),(0,.base 1)]}.layout = false ∧
    {Direct.trial with entry := [(17,.base 1)]}.layout = false ∧
    {Direct.trial with output := 30}.layout = false := by decide +kernel

-- With one word on the left and none on the right, K's loop has
-- zero iterations. The full image reads left[0] before testing right.
theorem extraRead :
    (Direct.trial.words[5]?.bind (Arm.decodeAt 5) = some (.load 5 0 false)) ∧
    (Direct.trial.words[6]?.bind (Arm.decodeAt 6) = some (.cbz 3 17)) ∧
    allowed Direct.trial.modes (args 0) false 0 ∧
    (∀ h, Direct.portable ⟨args 0,fun _ => 0,h⟩ = .done 1 h) := by
  refine ⟨by decide +kernel, by decide +kernel, ⟨0,0,.inl rfl,by decide,rfl⟩,?_⟩
  intro h
  rfl

theorem boundaries :
    Arm.decodeAt 0 0x97ffffff = none ∧
    Arm.decodeAt 1 0x97ffffff = some (.call 0) ∧
    Arm.decodeAt 0 0x95ffffff = some (.call 33554431) ∧
    Arm.decodeAt 0 0x96ffffff = none ∧
    Arm.decodeAt 0 0x54000010 = none ∧
    Arm.decodeAt 0 0xf8408400 = none ∧
    Arm.decodeAt 0 0xf8008400 = none ∧
    Arm.decodeAt 0 0xd65f0220 = none ∧
    Arm.decodeAt 0 0xd65f03c0 = some .ret := by decide +kernel

end Wrong
