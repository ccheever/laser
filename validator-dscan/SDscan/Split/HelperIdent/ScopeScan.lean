import SDscan.Split.HelperIdent.TuneScope
import SShape.Split.Values.Proof

/-! [inferred] The shortened shaped LF scan retains the stronger private
frame exclusion of the real tuned byte load. Its descriptor and cursor agree
at the actual load address, independently of byte equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve source read provenance.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape SShape.Split.Values MacroPaths Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem scan_source_scope (frame : Addr) (mode : Nat) (bound : mode < 3) (s : FragmentV1Machine.State) :
    Path frame (instructions (sourcePlan mode)) s ↔
      (mode = 0 ∨ Classified frame ⟨true,descriptor s.machine+s.machine.x 13,1⟩) := by
  match mode with
  | 0 => simp [sourcePlan,sourceOutsidePlan,instructions,Path,Primitive,s76,s77,s78,s79,s87,Lower.accesses]
  | 1 =>
    simp [sourcePlan,sourceStopPlan,sourceEnterPlan,instructions,Path,Primitive,s76,s77,s78,s79,s80,s81,s82,s83,s84,s85,s86,s87,
      Word.exec,Arm64.execMemory,Arm64.execAdd,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,
      State.read,State.write,State.readX,State.writeX,Arm64.operand,Arm64.shift,Arm64.Width.bits,Arm64.extend,descriptor,Lower.accesses,Arm64.Size.bytes,BitVec.setWidth_eq] <;> rfl
  | 2 =>
    simp [sourcePlan,sourceMorePlan,sourceStopPlan,sourceEnterPlan,instructions,Path,Primitive,s76,s77,s78,s79,s80,s81,s82,s83,s84,s85,s86,s87,s88,s89,s90,
      Word.exec,Arm64.execMemory,Arm64.execAdd,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,
      State.read,State.write,State.readX,State.writeX,Arm64.operand,Arm64.shift,Arm64.Width.bits,Arm64.extend,descriptor,Lower.accesses,Arm64.Size.bytes,BitVec.setWidth_eq] <;> rfl
  | n+3 => omega

 theorem scan_target_scope (frame : Addr) (mode : Nat) (bound : mode < 3) (s : FragmentV1Machine.State) :
    Path frame (instructions (targetPlan mode)) s ↔
      (mode = 0 ∨ Classified frame ⟨true,descriptor s.machine+s.machine.x 13,1⟩) := by
  match mode with
  | 0 => simp [targetPlan,targetOutsidePlan,instructions,Path,Primitive,t76,t77,Lower.accesses]
  | 1 =>
    simp [targetPlan,targetStopPlan,instructions,Path,Primitive,t76,t77,t78,t79,t80,t81,
      Word.exec,Arm64.execMemory,Arm64.execAdd,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,
      State.read,State.write,State.readX,State.writeX,Arm64.operand,Arm64.shift,Arm64.Width.bits,Arm64.extend,descriptor,Lower.accesses,Arm64.Size.bytes,BitVec.setWidth_eq] <;> rfl
  | 2 =>
    simp [targetPlan,targetMorePlan,instructions,Path,Primitive,t76,t77,t78,t79,t80,t81,t82,t83,
      Word.exec,Arm64.execMemory,Arm64.execAdd,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,
      State.read,State.write,State.readX,State.writeX,Arm64.operand,Arm64.shift,Arm64.Width.bits,Arm64.extend,descriptor,Lower.accesses,Arm64.Size.bytes,BitVec.setWidth_eq] <;> rfl
  | n+3 => omega

 theorem scan_scope (run : SShape.Run) (mode : Nat) (bound : mode < 3)
    (source target : FragmentV1Machine.State) (pair : MachinePair run 76 source target)
    (equal : LiveEq (ordinaryLive 76) source.machine target.machine)
    (scope : Path run.a.frames (instructions (sourcePlan mode)) source) :
    Path run.a.frames (instructions (targetPlan mode)) target := by
  have footprint := STune.Split.Values.SourceReads.direct run.a source true (1#5) (⟨2452,by decide⟩ : Fin 3238)
    pair.sourceBase run.entry.frameNoWrap (by decide +kernel)
  have address : (Arm64.address source.machine (6#5) (.offset (19616#64))).1 =
      (Arm64.address target.machine (6#5) (.offset (19616#64))).1 := by
    change source.machine.x 6+19616#64 = target.machine.x 6+19616#64
    rw [pair.sourceBase,pair.targetBase]
  have value := read_on run source target pair.memory .x (1#5) (6#5) (6#5) (.offset (19616#64)) (.offset (19616#64))
    (by decide) footprint address
  have descriptors : descriptor source.machine = descriptor target.machine := by
    simpa [STune.Split.Values.loadValue,Arm64.address,State.readX,Arm64.Size.bytes,descriptor] using value
  have cursor := equal.register 13 input13
  rw [scan_source_scope _ mode bound source] at scope
  rw [scan_target_scope _ mode bound target,←cursor,←descriptors]
  exact scope

#print axioms scan_scope
end SDscan.Split.HelperIdent.FrameScope
