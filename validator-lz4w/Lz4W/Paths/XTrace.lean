import Lz4W.Paths.XMachine

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] Finite instruction traces for the two frozen extension loops.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — every trace uses actual fetched words.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def xInstr : Nat → Instr
  | 52 => .addSub .x64 true false 13 3 (.shifted 2 .lsl 0)
  | 53 | 125 => .addSub .x64 true true 31 0 (.shifted 1 .lsl 0)
  | 54 => .branchCond 2 720
  | 55 | 127 => .memory true .b 12 0 (.post 1)
  | 56 | 130 => .addSub .x64 true false 14 13 (.shifted 7 .lsl 0)
  | 57 | 128 => .addSub .x64 true true 31 7 (.shifted 13 .lsl 0)
  | 58 => .branchCond 8 704
  | 59 | 131 => .addSub .x64 true true 31 12 (.shifted 14 .lsl 0)
  | 60 => .branchCond 8 696
  | 61 | 133 => .addSub .x64 false false 7 7 (.shifted 12 .lsl 0)
  | 62 | 134 => .addSub .w32 true true 31 12 (.imm 255)
  | 63 | 135 => .branchCond 0 (-40)
  | 123 => .moveWide .x64 .movz 7 19 0
  | 124 => .addSub .x64 true false 13 3 (.shifted 2 .lsl 0)
  | 126 => .branchCond 2 432
  | 129 => .branchCond 8 420
  | 132 => .branchCond 8 408
  | _ => .branchReg 30 true

def xWords : List Nat := [52,53,54,55,56,57,58,59,60,61,62,63,
  123,124,125,126,127,128,129,130,131,132,133,134,135]

theorem xInstr_word (j : Nat) (h : j ∈ xWords) :
    Image.instructions[j]? = some (xInstr j) := by
  rw [Image.lookup_eq]
  simp only [xWords, List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at h
  rcases h with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

abbrev execTrace := Machine.execWords xInstr

abbrev TraceOk (c : Context) :=
  Machine.WordsSafe xInstr (fun j s => j ∈ xWords ∧ Placed c.base s.mem ∧
    s.pc = pc c j ∧ AccessSafe c.args (xInstr j) s)

theorem trace_segment (c : Context) (js : List Nat) (s : State) (h : TraceOk c js s) :
    Segment c s (execTrace js s) js.length := by
  cases js with
  | nil => exact segment_refl c s
  | cons j js =>
    exact Machine.words_segment xInstr id _ c (j :: js) s
      (fun k _ _ hk => ⟨xInstr_word k hk.1, hk.2.2.1, hk.2.2.2⟩) h.1.2.1 h

@[simp] theorem trace_nil (s : State) : execTrace [] s = s := rfl

end Lz4W.Paths.X
