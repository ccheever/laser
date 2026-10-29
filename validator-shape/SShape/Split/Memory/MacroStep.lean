import SShape.Split.Memory.MacroCases

/-! [inferred] Every pure macro is an actual located source prefix with the
exact frozen emission. Complete memory and ghosts frame, while only demanded
ordinary scalars and the separately relocated saved links are carried.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose checked pure CFGs with the independent memory invariant.
-/
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem pure_pc (word : Instr) (allowed : SPromote.PureSound.supported word = true) (state : Arm64.State) :
    (Arm64.exec word state).pc = state.pc+4 := by
  cases word <;> simp_all [SPromote.PureSound.supported,Arm64.exec]

theorem linear_pc (words : List Instr) (checked : words.all SPromote.PureSound.supported = true)
    (state : FragmentV1Machine.State) :
    (Word.execute words state).machine.pc = state.machine.pc+BitVec.ofNat 64 (4*words.length) := by
  induction words generalizing state with
  | nil => simp [Word.execute]
  | cons word rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    rw [Word.execute,ih checked.2]
    change (Arm64.exec word state.machine).pc+_ = _
    rw [pure_pc word checked.1]
    simp only [List.length_cons,Nat.mul_add,Nat.mul_one,BitVec.ofNat_add]
    bv_omega

theorem step (run : Run) (m : Data) (verified : Verified m) (source target : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = run.a.imageBase) (pair : Machine run m.start source target) :
    ∃ words : List Instr, words ≠ [] ∧ Word.Located STune.tunedImage words source ∧
      SShape.project words source = m.target ∧
      Machine run m.stop (Word.execute words source) (Word.execute m.target target) := by
  have geometry := interface m verified.checked
  have before := geometry.before
  have stopBound := geometry.bound
  have bound : m.start < 4419 := by omega
  let k := caseIndex (source.machine.x (inputReg m))
  have cover := interval_cover (source.machine.x (inputReg m))
  have kBound : k < 9 := cover.1
  have range : Interval k (source.machine.x (inputReg m)) := cover.2
  obtain ⟨atPC,sourcePC⟩ := verified.control k kBound source run.a.imageBase pair.sourcePC range
  have bounds := path_bounds m verified.pinned verified.checked k kBound
  have located := located_indices m verified.pinned verified.checked run.a.imageBase (indices m k) source entry bounds.2 atPC
  have emitted := projected m verified.pinned verified.checked k kBound run.a.imageBase source entry atPC
  have frames := trace_frames m verified.checked k
  have byteFrame := RegionFrame.memory (clobbers m) (trace m k) frames.1 source
  have targetFrame := RegionFrame.memory (clobbers m) m.target frames.2 target
  have bytes := SPromote.MemoryFrame.pair_frame (Bytes.Domain run.a) source target _ _ pair.bytes
    (fun address _ => byteFrame address) (fun address _ => targetFrame address)
  have links := Links.frame run source target _ _ pair.links
    (RegionFrame.registers (clobbers m) (trace m k) frames.1 source 30 geometry.linkDead)
    (RegionFrame.registers (clobbers m) m.target frames.2 target 30 geometry.linkDead)
    (fun offset _ byte _ => byteFrame (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte))
    (fun offset _ byte _ => (targetFrame (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)).1)
  have inputLive : (inputReg m).val ∈ (Demand.row m.start).live := by
    simpa only [inputReg,Nat.mod_eq_of_lt geometry.srcBound] using geometry.inputLive
  have payload := verified.payload k kBound source target range (pair.shared.1 (inputReg m) inputLive)
  have parts := verified.checked
  simp only [regionCheck,Bool.and_eq_true,decide_eq_true_eq] at parts
  have shared : Shared m.stop (Word.execute (trace m k) source).machine (Word.execute m.target target).machine := by
    constructor
    · intro q member
      have choice := of_decide_eq_true (List.all_eq_true.mp parts.1.1.1.1.2 q.val member)
      rcases choice with written | unchanged
      · have same : q = outputReg m := Fin.ext (by
          change q.val = m.dst%31
          rw [Nat.mod_eq_of_lt geometry.dstBound]
          exact written)
        rw [same]
        exact payload
      · rw [RegionFrame.registers (clobbers m) (trace m k) frames.1 source q unchanged,
          RegionFrame.registers (clobbers m) m.target frames.2 target q unchanged]
        exact pair.shared.1 q (Demand.carry m.start bound m.stop geometry.successor q.val member (by
          rw [geometry.definitions]
          exact unchanged))
    · intro member
      exact False.elim (geometry.flagsDead member)
  have targetPC : (Word.execute m.target target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point m.stop) := by
    rw [linear_pc m.target parts.1.2 target,pair.targetPC,←geometry.startPoint,geometry.stopPoint,
      Nat.mul_add,BitVec.ofNat_add]
    bv_omega
  have targetActual : m.target = Certificate.emitted m.start := by
    have pin := verified.pinned
    simp only [MacroData.pin,Bool.and_eq_true,decide_eq_true_eq] at pin
    exact pin.1.1.2
  have sourceReserved := SClean.ReservedPath.execute (trace m k) source (fun word member =>
    STune.tuned_placement.2.2.2.2.2.2.2.2.2.2.1 word
      (Word.located_member STune.tunedImage (trace m k) source located word member))
  have targetReserved := SClean.ReservedPath.execute m.target target (by
    rw [targetActual]
    exact Machine.emitted_reserved m.start bound)
  refine ⟨trace m k,?_,located,emitted,⟨sourcePC,targetPC,sourceReserved.2.1.trans pair.sourceBase,
    targetReserved.2.1.trans pair.targetBase,sourceReserved.1.trans (pair.stack.trans targetReserved.1.symm),bytes,links,shared⟩⟩
  intro empty
  apply bounds.1
  exact List.map_eq_nil_iff.mp empty

end SShape.Split.Memory.MacroData
