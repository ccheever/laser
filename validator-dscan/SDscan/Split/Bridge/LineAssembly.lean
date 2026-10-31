import SDscan.Split.Bridge.Prefix
import SDscan.Split.Line.IndirectProvenance

/-! [inferred] Conditional Line assembly uses the existing indirect-memory
interface. It bypasses the unfinished first-obstruction mirror, preserving
the stronger footprints of all inherited substitutions instead.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge provenance at every actual source prefix.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000

theorem line_slots : GoodSlots Line.protectedSlots := by
  unfold GoodSlots
  decide +kernel

theorem line_public_byte (run : Run 3) (address : Addr) (domain : PublicByte run.a address) :
    Line.SharedByte run address := by
  rcases domain with outside | ⟨byte,bound,rfl⟩
  · change Overlay (before 3).toArtifact run.a.imageBase run.target.machine.mem address = _
    unfold Overlay
    apply if_neg
    change ¬ (run.a.imageBase.toNat ≤ address.toNat ∧
      address.toNat < run.a.imageBase.toNat+4*(before 3).words.length)
    rw [show (before 3).words.length = 6105 from word_count 3]
    exact outside
  · have source := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
    have target := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
    have found : run.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
        some ⟨SClean.PoolBytes.threshold.name,run.a.imageBase+24108⟩ := by rw [run.entry.pools]; rfl
    have inside : byte < SClean.PoolBytes.threshold.bytes.length := by
      rw [SClean.PoolBytes.threshold_size]
      exact bound
    have left := SClean.PoolBytes.matched lexerS3 run.a _ source.2.2.2.2.2.2.2.2.2
      _ SClean.PoolBytes.threshold_member _ found byte inside
    have right := SClean.PoolBytes.matched lexerS3 run.a _ target.2.2.2.2.2.2.2.2.2
      _ SClean.PoolBytes.threshold_member _ found byte inside
    exact left.trans right.symm

theorem line_source_footprint (bridge : StageReplay 3 Line.protectedSlots)
    (run : Run 3) (trace : Line.SourceTrace run) (instruction : Instr)
    (rest : List Instr) (state : FragmentV1Machine.State)
    (history : Line.History run trace (instruction::rest) state) :
    Footprint run.a Line.protectedSlots instruction state := by
  have admitted := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 3 run.a run.memory run.target run.machine
  have entry := Reference.artifact 3 run.a run.target run.entry
  obtain ⟨old,_,_,⟨path⟩⟩ := bridge run.a (Reference.state 3 run.a run.target).machine.mem
    (Reference.state 3 run.a run.target) admitted machine entry
  have policyAt := path.prefix entry
  have decoded := trace.decoded
  have inCode := trace.inCode
  rw [history.split,Word.decodes_append] at decoded
  rw [history.split,Word.inCode_append] at inCode
  have currentDecoded := history.decoded.1
  have currentCode := history.inCode.1
  rw [history.atState] at currentDecoded currentCode ⊢
  exact policyAt history.headCode instruction decoded.1 inCode.1 currentDecoded currentCode

theorem line_indirect (bridge : StageReplay 3 Line.protectedSlots)
    (run : Run 3) (trace : Line.SourceTrace run) : Line.IndirectProvenance run trace := by
  constructor
  · intro size rt rn mode rest state history _nonframe byte small
    have footprint := line_source_footprint bridge run trace _ rest state history
    apply line_public_byte run
    exact footprint.reads ⟨true,(Arm64.address state.machine rn mode).1,size.bytes⟩
      (by simp only [Lower.accesses,List.mem_singleton]) rfl byte small
  · intro size rt rn mode rest state history nonframe
    have footprint := line_source_footprint bridge run trace _ rest state history
    exact footprint.stores (by cases mode <;> simp_all [DirectFrameStore]) _ _
      (by simp only [Arm64.Conformance.stores,List.mem_singleton])

theorem line_of_stage_replay (bridge : StageReplay 3 Line.protectedSlots) : LineRow :=
  Line.proof_of_indirect_provenance (line_indirect bridge)

theorem line_of_bridge (bridge : StageBridge) : LineRow :=
  line_of_stage_replay (bridge 3 (Or.inr rfl) _ line_slots)

#print axioms line_of_bridge
#print axioms line_slots
end SDscan.Split.Bridge
