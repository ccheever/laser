import SDscan.Split.Line.Empty.BaselineFrame

/-! [inferred] Every scalar data domain starts with identical bytes in the
scalar and before-3 images. Entire private frames are retained as well.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose initial domain equality for a real prefix bridge.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Retained (run : Run 3) (address : Addr) : Prop := Empty.FrameByte run address ∨ Baseline.Domain run.a address

theorem initial_fixed (run : Run 3) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a)
    (address : Addr) (inside : region.Contains address) :
    (Reference.state 3 run.a run.target).machine.mem address = (Baseline.scalar run).machine.mem address := by
  have entry3 := Reference.artifact 3 run.a run.target run.entry
  have machine3 := Reference.machine 3 run.a run.memory run.target run.machine
  have contract3 := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have entry2 := Reference.artifact 2 run.a (Baseline.third run) entry3
  have machine2 := Reference.machine 2 run.a (Baseline.third run).machine.mem (Baseline.third run) machine3
  have contract2 := Reference.admitted 2 run.a (Baseline.third run).machine.mem (Baseline.third run) contract3 machine3 entry3
  have entry1 := Reference.artifact 1 run.a (Baseline.second run) entry2
  have contract1 := Reference.admitted 1 run.a (Baseline.second run).machine.mem (Baseline.second run) contract2 machine2 entry2
  have step2 := Reference.preserve 2 run.a (Baseline.third run).machine.mem (Baseline.third run) contract3 entry3
    region member address inside
  have step1 := Reference.preserve 1 run.a (Baseline.second run).machine.mem (Baseline.second run) contract2 entry2
    region member address inside
  have step0 := Reference.preserve 0 run.a (Baseline.first run).machine.mem (Baseline.first run) contract1 entry1
    region member address inside
  exact (step0.trans (step1.trans step2)).symm

theorem initial_pool (run : Run 3) (byte : Nat) (bound : byte < 309) :
    (Reference.state 3 run.a run.target).machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) =
    (Baseline.scalar run).machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) := by
  have source := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have scalar := (Baseline.admitted run).1
  have found : run.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,run.a.imageBase+24108⟩ := by rw [run.entry.pools]; rfl
  have inside : byte < SClean.PoolBytes.threshold.bytes.length := by rw [SClean.PoolBytes.threshold_size]; exact bound
  have left := SClean.PoolBytes.matched lexerS3 run.a _ source.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found byte inside
  have right := SClean.PoolBytes.matched lexerS3 run.a _ scalar.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found byte inside
  exact left.trans right.symm

theorem initial_retained (run : Run 3) (address : Addr) (inside : Retained run address) :
    (Reference.state 3 run.a run.target).machine.mem address = (Baseline.scalar run).machine.mem address := by
  rcases inside with frame | domain
  · exact Empty.initial_frame run address frame
  · rcases domain.1 with ⟨region,member,inside⟩ | ⟨byte,bound,equal⟩
    · exact initial_fixed run region member address inside
    · rw [equal]
      exact initial_pool run byte bound

#print axioms initial_retained
end SDscan.Split.Line.Prior
