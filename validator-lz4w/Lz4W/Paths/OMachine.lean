import Lz4W.Machine
import Validator.Lower.Conditions

/-! [observed] Scalar equations and specializations of shared word paths for slice O.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — actual scalar paths and exact-buffer offset loads.
-/
namespace Lz4W.Paths.O
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem exec_sub (s : State) (d r m : Reg) :
    exec (.addSub .x64 true false d r (.shifted m .lsl 0)) s =
      {s.writeX d (s.readX r - s.readX m) with pc := s.pc + 4} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, shift, Width.bits]

@[simp] theorem exec_cmp (s : State) (r m : Reg) :
    exec (.addSub .x64 true true 31 r (.shifted m .lsl 0)) s =
      {s with pc := s.pc + 4, flags := cmpFlags (s.readX r) (s.readX m)} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, shift, Width.bits,
    State.writeX, cmpFlags]

@[simp] theorem exec_cmpi (s : State) (r : Reg) (v : Addr) (hr : r.toNat < 31) :
    exec (.addSub .x64 true true 31 r (.imm v)) s =
      {s with pc := s.pc + 4, flags := cmpFlags (s.readX r) v} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, Width.bits,
    State.writeX, State.readX, hr, cmpFlags]

@[simp] theorem exec_cmp32i (s : State) (r : Reg) (v : Addr) (hr : r.toNat < 31) :
    exec (.addSub .w32 true true 31 r (.imm v)) s =
      {s with pc := s.pc + 4, flags := cmpFlags ((s.readX r).setWidth 32) (v.setWidth 32)} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, Width.bits,
    State.writeX, State.readX, hr, cmpFlags]

abbrev Word := Nat × Instr

abbrev execute := Machine.execWords (Prod.snd : Word → Instr)

def listed (path : List Word) : Prop :=
  ∀ p ∈ path, Image.instructions[p.1]? = some p.2

abbrev checked (c : Context) :=
  Machine.WordsSafe (Prod.snd : Word → Instr)
    (fun p s => s.pc = pc c p.1 ∧ AccessSafe c.args p.2 s)

theorem segment_of_checked (c : Context) (path : List Word) (s : State)
    (hi : listed path) (hp : Placed c.base s.mem) (hc : checked c path s) :
    Segment c s (execute path s) path.length :=
  Machine.words_segment Prod.snd Prod.fst _ c path s
    (fun p h _ hp => ⟨hi p h, hp.1, hp.2⟩) hp hc

end Lz4W.Paths.O
