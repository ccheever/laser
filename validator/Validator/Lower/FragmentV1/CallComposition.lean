import Validator.Lower.FragmentV1.Calls
import Validator.Lower.FragmentV1.CompactMemory
import Validator.Lower.FragmentV1.Structured
import Validator.Lower.FragmentV1.CallDAG

/-!
[inferred] Actual result copies and whole-call path composition. Callee
summaries are supplied by a smaller call-DAG induction; lifting aliases and
inactive frames back into a full StateRel remains a separate obligation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — spill, prepare, BL, callee return, reload, then copy results.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def compactWriteHome (layout : FunctionFrame) (home : Home) (src : Fin 31) : List Arm64.Instr :=
  if home.indirect then
    compactMemoryAt true .x 16 6 (layout.offset+home.offset) ++
      compactMemoryAt false (scalarSize home.ty) src 16 0
  else match home.register with
    | some r => [move r src]
    | none => compactMemoryAt false (scalarSize home.ty) src 6 (layout.offset+home.offset)

def copyResult (resultOffset : Nat) (caller : FunctionFrame) (home : Home) : List Arm64.Instr :=
  compactMemoryAt true .x 0 6 resultOffset ++ compactWriteHome caller home 0

theorem compactWriteHome_indirect (s : Arm64.State) (layout : FunctionFrame) (home : Home)
    (hi : home.indirect = true) (ht : home.ty ≠ .lane128) :
    (Lower.execList (compactWriteHome layout home 0) s).mem =
      s.mem.writeLE (s.mem.readLE (s.x 6+BitVec.ofNat 64 (layout.offset+home.offset)) 8)
        (scalarSize home.ty).bytes ((s.x 0).setWidth (8*(scalarSize home.ty).bytes)) := by
  simp [compactWriteHome, hi, compactMemoryAt_store, compactMemoryAt_load,
    compactMemoryAt_load_mem, compactMemoryAt_load_other, scalarSize_ne_q _ ht, Arm64.Size.bytes]

theorem copyResult_register (s : Arm64.State) (resultOffset : Nat) (caller : FunctionFrame)
    (home : Home) (r : Fin 31) (hi : home.indirect = false) (hr : home.register = some r) :
    (Lower.execList (copyResult resultOffset caller home) s).x r =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 resultOffset) 8 ∧
    (Lower.execList (copyResult resultOffset caller home) s).mem = s.mem := by
  simp [copyResult, compactWriteHome, hi, hr, move_correct, compactMemoryAt_load,
    compactMemoryAt_load_mem, Arm64.Size.bytes]

theorem copyResult_frame (s : Arm64.State) (resultOffset : Nat) (caller : FunctionFrame)
    (home : Home) (hi : home.indirect = false) (hr : home.register = none) (ht : home.ty ≠ .lane128) :
    (Lower.execList (copyResult resultOffset caller home) s).mem =
      s.mem.writeLE (s.x 6+BitVec.ofNat 64 (caller.offset+home.offset))
        (scalarSize home.ty).bytes
        ((s.mem.readLE (s.x 6+BitVec.ofNat 64 resultOffset) 8).setWidth (8*(scalarSize home.ty).bytes)) := by
  simp [copyResult, compactWriteHome, hi, hr, compactMemoryAt_store, compactMemoryAt_load,
    compactMemoryAt_load_mem, compactMemoryAt_load_other, scalarSize_ne_q _ ht, Arm64.Size.bytes]

theorem copyResult_indirect (s : Arm64.State) (resultOffset : Nat) (caller : FunctionFrame)
    (home : Home) (hi : home.indirect = true) (ht : home.ty ≠ .lane128) :
    (Lower.execList (copyResult resultOffset caller home) s).mem =
      s.mem.writeLE (s.mem.readLE (s.x 6+BitVec.ofNat 64 (caller.offset+home.offset)) 8)
        (scalarSize home.ty).bytes
        ((s.mem.readLE (s.x 6+BitVec.ofNat 64 resultOffset) 8).setWidth (8*(scalarSize home.ty).bytes)) := by
  simp [copyResult, compactWriteHome_indirect, hi, ht, compactMemoryAt_load,
    compactMemoryAt_load_mem, compactMemoryAt_load_other, Arm64.Size.bytes]

/-- BL records precisely the post-BL call-continuation address. -/
theorem bl_boundary (s : Arm64.State) (off base : Addr) (returnByte entryByte : Nat)
    (hr : s.pc+4 = base+BitVec.ofNat 64 returnByte)
    (he : s.pc+off = base+BitVec.ofNat 64 entryByte) :
    (Arm64.exec (.branch true off) s).x 30 = base+BitVec.ofNat 64 returnByte ∧
      (Arm64.exec (.branch true off) s).pc = base+BitVec.ofNat 64 entryByte ∧
      (Arm64.exec (.branch true off) s).mem = s.mem := by
  rw [bl_correct]
  refine ⟨?_, he, rfl⟩
  exact (write_reg_same s 30 (s.pc+4)).trans hr

#print axioms copyResult_register
#print axioms copyResult_frame
#print axioms copyResult_indirect
end Recipe

namespace Calls
/-- The callee path includes its own LR save/restore/RET. Reloads and copies
follow the actual return point, rather than being folded into an IR summary. -/
theorem whole_call (p : Program) (image : Image) (caller callee beforeReturn resumed : Config)
    (dst : List Name) (name : Name) (args : List CallArg) (site : Site)
    (values : List Value) (expressions : List Expr) (n : Nat)
    (s spilled arguments linked returned reloaded final : FragmentV1Machine.State)
    (hprepare : prepareCall p caller dst name args = .ok callee)
    (hbody : Steps p n callee {beforeReturn with todo := .stmt (.ret expressions) :: beforeReturn.todo})
    (hvalues : evalList beforeReturn.frame beforeReturn.state expressions = .ok values)
    (hreturn : returnValues beforeReturn values = .ok (.next resumed))
    (hspill : Word.Segment image s spilled) (hargs : Word.Segment image spilled arguments)
    (hbl : Word.Segment image arguments linked) (hcallee : Word.Segment image linked returned)
    (hreload : Word.Segment image returned reloaded) (hcopies : Word.Segment image reloaded final) :
    Word.SimulationPath p image
      {caller with todo := .stmt (.call dst name args site) :: caller.todo} resumed s final := by
  refine ⟨⟨1+(n+1), ?_⟩, hspill.trans (hargs.trans (hbl.trans (hcallee.trans (hreload.trans hcopies))))⟩
  exact (Steps.single (step_call p caller callee dst name args site hprepare)).trans
    (hbody.trans (Steps.single (step_return p beforeReturn expressions values (.next resumed) hvalues hreturn)))

#print axioms whole_call
end Calls
end Validator.Lower.FragmentV1
