-- Append to words.selection.lean to check the independent decoder.
-- @ref LLP 0049.011.002#revision — charge both copies of every slot.
namespace Laser.Machine
private def withSlots (n : Nat) : Program :=
  ⟨[0], 1, [0], none, [(0,0)], 0, 0, false, false, true, [],
   [.arg 0, .loop 1 (List.replicate n 0) ⟨[], List.replicate n 0⟩], [1]⟩

set_option maxRecDepth 4096 in
example : (portable (withSlots 127)).isSome = true := by decide +kernel
example : (portable (withSlots 128)).isSome = false := by decide +kernel
example : (portable { (withSlots 2) with
  body := (withSlots 2).body ++ [.slot 1 2], results := [2] }).isSome = false := by decide +kernel

private def twice (x : Lanes) := Lanes.add x x
private def sixteen := twice (twice (twice (twice (.count (.word 0)))))
private def full (_ : Nat) : Word := 0xffffffffffffffff
example : laneBound sixteen = 128 := by decide +kernel
example : laneBound (twice sixteen) = 256 := by decide +kernel
example : (sixteen.read full 0).toNat = 128 := by decide +kernel
example : ((twice sixteen).read full 0).toNat = 0 := by decide +kernel
end Laser.Machine
