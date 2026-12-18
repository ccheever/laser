-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import CarryValues
namespace ArmBlock.Values.Tests

def dirty : State := ⟨fun i => if i = 9 then 4294967297 else 1,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩
def anyPost : Rel := fun _ _ _ _ => True
abbrev matchesAt := both anyPost 0 dirty 0 dirty

-- A W store can truncate. An address cannot. Even identical
-- numerical addresses need a matching read permission.
example : matchesAt (.write 9 2 (.plus 4)) (.write 10 2 (.plus 4)) :=
  ⟨rfl,rfl,rfl,trivial⟩
example : ¬ matchesAt (.read 13 0 9) (.read 13 0 10) :=
  fun h => (by decide : dirty.r 0 + dirty.r 9 ≠ dirty.r 0 + dirty.r 10) h.2.2.1
example : ¬ matchesAt (.read 13 0 9) (.read 13 4 9) :=
  fun h => (by decide : 0 ≠ 4) h.1
example : ¬ matchesAt (.output false 9 0 (.plus 0)) (.output true 9 0 (.plus 0)) :=
  fun h => Bool.false_ne_true h.1

def write (n : Nat) : Option Op := some (.storePost n 2 (.plus 4))
def original : Path.Code := [write 9, some .ret]
def copyThenWrite (n : Nat) : Path.Code :=
  [some (.act (.copy 10 9)),some (.act (.mov 9 7)),write n,some .ret]

def accepts (code : Path.Code) :=
  wp original code (loop 0 0 [] [] []) 8 false 0 dirty 0 dirty

-- Changing the original after copying invalidates only that operand.
example : accepts (copyThenWrite 10) := ⟨rfl,rfl,rfl,rfl,rfl⟩
example : ¬ accepts (copyThenWrite 9) := by
  intro h
  exact (by decide : W 4294967297 ≠ W 7) h.2.2.1

example : ¬ accepts [some .ret] := fun h => h
example : ¬ accepts [write 9,some (.loadByte 12 0 9),some .ret] :=
  fun h => h.2.2.2
-- A target that just jumps to the cut cannot make progress.
example : ¬ accepts [some (.jump 0)] := fun h => h
-- The cut after the write still needs a source step on the next
-- visit. No amount of target-only recursion discharges that duty.
example : ¬ wp original [write 9,some (.jump 1)] (loop 1 1 [] [] [])
    8 false 1 dirty 1 dirty := fun h => h

-- At a taken zero branch only the tested low word is known to be
-- zero. The two return expressions are otherwise unrelated.
example (s : State) :
    wp [some (.zero 9 2),some .ret,some (.act (.copy 0 9)),some .ret]
      [some (.zero 9 2),some .ret,some (.act (.mov 0 0)),some .ret]
      (loop 10 10 [] [] []) 8 false 0 s 0 s := by
  simp [wp,loop,observe,ordinary,independent,both,exec,State.set,Option.join]

-- The byte continuation may rely on the bound established by shift.
example : both (fun _ s _ _ => s.r 3 < 256) 0 dirty 0 dirty
    (.read 3 0 9) (.read 5 0 9) :=
  ⟨rfl,rfl,rfl,fun _ h => h⟩
end ArmBlock.Values.Tests
