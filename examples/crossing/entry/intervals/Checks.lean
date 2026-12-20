-- @ref LLP 0049.017.013.012#known-bits
-- Appended to the generated checker before the application proof.
open Batch
private def raw : File := {regs := [(1,.data (.arg 1)),(2,.whole (.lit 0) 7)]}

example : Bits.lowBits raw.regs (some 16) 1 5 = some 16 ∧
    Bits.lowBits raw.regs (some 16) 1 33 = none ∧
    Bits.lowBits raw.regs (some 16) 2 64 = some (7*2^32) := by decide +kernel

private def issue (f : File) (op : Bits) := f.extend 24 (some 16) [1,2,3,32,33] op
private def word (f : File) (d : Nat) := Bits.lowBits f.regs none d 64

-- The destination can also supply the source. A low word written
-- over an earlier high half can no longer supply those upper bits.
example : ((issue raw (.field true true 1 1 4 4)).bind (word · 1)) = some (2^64-1) ∧
    ((issue raw (.field false false 2 1 30 4)).bind (word · 2)) = some 64 ∧
    (issue raw (.field true false 2 1 32 32)).isSome = false ∧
    word (raw.set 2 (.data (.lit 3))) 2 = none ∧
    word (raw.word 2 (.lit 3)) 2 = some 3 := by decide +kernel

private def shift (n : Nat) (wide : Bool) := do
  let f ← issue (raw.word 1 (.lit n)) (.invert wide 2 0)
  let g ← issue f (.shift wide true 2 2 1)
  word g 2

example : shift 64 true = some (2^64-1) ∧ shift 65 true = some (2^63-1) ∧
    shift 32 false = some (2^32-1) ∧ shift 31 false = some 1 := by decide +kernel

private def lanes (wide : Bool) := do
  let f ← issue raw (.invert true 2 0)
  let g ← issue f (.move true true 0 2)
  let v ← issue g (.move wide true 0 2)
  ([128,129,130,131].mapM (datum v.regs) : Option (List E))

example : lanes true = some [.lit 4294967295,.lit 4294967295,.lit 0,.lit 0] ∧
    lanes false = some [.lit 4294967295,.lit 0,.lit 0,.lit 0] ∧
    Bits.widened false 8 0 0x807f = 0xff80007f ∧
    Bits.widened true 8 0 0x807f = 0x0080007f := by decide +kernel

example : Bits.position 0 8 (Bits.delta true (2^64-1) 5) = some 8 ∧
    Bits.position 1 8 (Bits.delta true (2^64-1) 5) = none ∧
    Bits.position 0 8 (Bits.delta false (2^64-1) 2) = none ∧
    Bits.position 8 8 (Bits.delta false (2^64-1) 2) = some 7 ∧
    Bits.position 4 8 3 = none := by decide +kernel

-- A call forgets even known high bits of an untouched register.
private def invokeLow := do
  let sub : Local.Checked := ⟨⟨0,9,[],3,[3]⟩,2,⟨0,0,.lit 0⟩⟩
  let g : Graph := ⟨fun _ => none,0,9,[],[3],[sub],[]⟩
  let (out,_) ← g.invoke raw 9 ⟨0,0,[]⟩
  return (Bits.lowBits out.regs none 2 32, word out 2)

example : invokeLow = some (some 0,none) := by decide +kernel

private def cost (extra : Nat) : Option Nat := do
  let g ← prepared
  let (_,w) ← g.explore (start false 0 params) chunks ⟨extra,0,[]⟩
  return w.spent
-- Independently check the final in-range charge and the first
-- rejected charge against the same set of proved chunks.
example : cost 0 = some 1139 ∧ cost 1 = none := by
  unfold cost
  run_tac do useChunks
  decide +kernel
end Laser.Entry
