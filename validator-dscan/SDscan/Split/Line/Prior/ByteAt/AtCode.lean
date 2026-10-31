import SDscan.Split.Line.Prior.Sentinel
import SShape.Split.Values.ProjectionAsm

/-! [observed] Literal unchanged byte-at words, independently pinned to both
line images. Summaries below are adapted locally from the concurrent helper
lane's At family, 2026-10-31; no other dscan row module is imported.
-- @ref LLP 0002.003#34-producers — isolate a real matched callee return for the open prefix bridge.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
local instance : Inhabited Instr := ⟨.branch false 0⟩

def atCode : Array Instr := #[
  .memory false .x 30 6 (.offset 2808),
  .memory true .x 9 6 (.offset 2224),
  .memory true .x 12 6 (.offset 2280),
  .logical .x64 .orr false 1 31 (.shifted 12 .lsl 0),
  .addSub .x64 true true 31 9 (.shifted 12 .lsl 0),
  .branchCond 2 16,
  .memory true .x 1 6 (.offset 2272),
  .memory true .b 10 1 (.reg 9 .uxtx 0),
  .branch false 8,
  .moveWide .x64 .movz 10 0 0,
  .logical .x64 .orr false 0 31 (.shifted 10 .lsl 0),
  .memory false .x 10 6 (.offset 2288),
  .branch false 4,
  .memory true .x 30 6 (.offset 2808),
  .branchReg 30 true]
def atHead : List Instr := atCode.toList.take 6
def atRead : List Instr := (atCode.toList.drop 6).take 3
def atZero : List Instr := [(atCode.toList)[9]!]
def atTail : List Instr := atCode.toList.drop 10
def atPath (inside : Bool) : List Instr := atHead++(if inside then atRead else atZero)++atTail

theorem at_source_pin : ∀ j : Fin 15, codeAt (1267+j.val) = some atCode[j.val]! := by decide +kernel
theorem at_target_pin : ∀ j : Fin 15,
    Arm64.decode (WordTransport.wordAt 4 (1267+j.val)) = some atCode[j.val]! := by decide +kernel

def atIndex (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+2224) 8
def atCapacity (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+2280) 8
def atSource (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+2272) 8
def atResult (s : Arm64.State) : Addr :=
  if (atIndex s).toNat < (atCapacity s).toNat then
    (s.mem.readLE (atSource s+atIndex s) 1).setWidth 64 else 0
end SDscan.Split.Line.Prior.ByteAt
