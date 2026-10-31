import SDscan.Split.Line.Empty.Strong
import SDscan.Split.Line.BaselineShared

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compare scalar and before-3 private bytes through each actual overlay.
namespace SDscan.Split.Line.Empty
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def FrameByte (run : Run 3) (address : Addr) : Prop := ∃ offset, offset < 25904 ∧ address = run.a.frames+BitVec.ofNat 64 offset

theorem initial_frame (run : Run 3) (address : Addr) (inside : FrameByte run address) :
    (Reference.state 3 run.a run.target).machine.mem address = (Baseline.scalar run).machine.mem address := by
  obtain ⟨offset,bound,rfl⟩ := inside
  let region := privateFrameRegion lexerS3 run.a
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := by
    simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr rfl))))
  have contains := Hoare.CoreRules.region_offset_contains region run.entry.frameNoWrap offset bound
  have entry3 := Reference.artifact 3 run.a run.target run.entry
  have machine3 := Reference.machine 3 run.a run.memory run.target run.machine
  have contract3 := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have entry2 := Reference.artifact 2 run.a (Baseline.third run) entry3
  have machine2 := Reference.machine 2 run.a (Baseline.third run).machine.mem (Baseline.third run) machine3
  have contract2 := Reference.admitted 2 run.a (Baseline.third run).machine.mem (Baseline.third run) contract3 machine3 entry3
  have entry1 := Reference.artifact 1 run.a (Baseline.second run) entry2
  have contract1 := Reference.admitted 1 run.a (Baseline.second run).machine.mem (Baseline.second run) contract2 machine2 entry2
  have step2 := Reference.preserve 2 run.a (Baseline.third run).machine.mem (Baseline.third run) contract3 entry3
    region member _ contains
  have step1 := Reference.preserve 1 run.a (Baseline.second run).machine.mem (Baseline.second run) contract2 entry2
    region member _ contains
  have step0 := Reference.preserve 0 run.a (Baseline.first run).machine.mem (Baseline.first run) contract1 entry1
    region member _ contains
  exact (step0.trans (step1.trans step2)).symm

structure Mirror (run : Run 3) (source scalar : FragmentV1Machine.State) : Prop where
  data : Agree allKeys source.machine scalar.machine
  stack : source.machine.sp = scalar.machine.sp
  pc : source.machine.pc = scalar.machine.pc
  bytes : BytesEqual (FrameByte run) source.machine.mem scalar.machine.mem

theorem initial_mirror (run : Run 3) : Mirror run (Reference.state 3 run.a run.target) (Baseline.scalar run) :=
  ⟨⟨fun _ _ => rfl,fun _ => rfl,fun _ _ => rfl⟩,rfl,rfl,initial_frame run⟩

theorem frame_domain (run : Run 3) (source : FragmentV1Machine.State) (base : source.machine.x 6 = run.a.frames)
    (size : Size) (rt : Reg) (mode : Address) (checked : frameClass (.memory true size rt 6 mode) = true) :
    ∀ byte, byte < size.bytes → FrameByte run ((Arm64.address source.machine 6 mode).1+BitVec.ofNat 64 byte) := by
  cases mode with
  | offset off =>
    have parts := Bool.and_eq_true_iff.mp checked
    have form := of_decide_eq_true parts.1
    have same := form.1
    subst size
    intro byte bound
    have readBase : source.machine.readX 6 true = run.a.frames := by simpa +decide [State.readX] using base
    have encoded : off = BitVec.ofNat 64 off.toNat := by simp
    refine ⟨off.toNat+byte,by change byte < 8 at bound; omega,?_⟩
    change source.machine.readX 6 true+off+BitVec.ofNat 64 byte = _
    rw [readBase,encoded,BitVec.add_assoc,←BitVec.ofNat_add]
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt off.isLt]
  | reg rm ext amount | pre off | post off => contradiction

theorem mirror_read (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source scalar : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (inside : corridor (sourceIndex run source)) (related : Mirror run source scalar) :
    ∀ size rt rn mode, instruction = .memory true size rt rn mode →
      source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes =
      scalar.machine.mem.readLE (Arm64.address scalar.machine rn mode).1 size.bytes := by
  intro size rt rn mode actual
  have current := history.position
  have cert := corridor_facts _ inside instruction current.2.1
  have reads := cert.1
  rw [actual] at reads
  have baseReg : rn = 6 := of_decide_eq_true reads
  subst rn
  have address := memory_addresses allKeys source.machine scalar.machine related.data related.stack true size rt 6 mode
    (by simpa only [actual] using cert.2.2.2)
  rw [←address]
  apply read_equal
  intro byte small
  exact related.bytes _ (frame_domain run source history.facts.base size rt mode
    (by rw [←actual]; exact source_frame_class _ current.1 instruction current.2.1) byte small)

theorem mirror_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source scalar : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (inside : corridor (sourceIndex run source)) (related : Mirror run source scalar) :
    Mirror run (Word.exec instruction source) (Word.exec instruction scalar) := by
  have current := history.position
  have form := context_form instruction (source_context _ current.1 instruction current.2.1).2
  have shape := context_data_shape instruction form
  have inputs := (corridor_facts _ inside instruction current.2.1).2.2.2
  have reserved := source_reserved _ current.1 instruction current.2.1
  refine ⟨context_agree instruction form allKeys allKeys source.machine scalar.machine related.data related.pc
    related.stack inputs (fun _ member _ => member) (mirror_read run trace instruction rest source scalar history inside related),
    (reserved source.machine).1.trans (related.stack.trans (reserved scalar.machine).1.symm),
    context_pc instruction allKeys source.machine scalar.machine related.data related.pc related.stack inputs,?_⟩
  change BytesEqual (FrameByte run) (Arm64.exec instruction source.machine).mem (Arm64.exec instruction scalar.machine).mem
  cases shape with
  | free _ checked =>
    rw [no_stores_memory instruction source.machine (data_free_effects instruction checked source.machine).2,
      no_stores_memory instruction scalar.machine (data_free_effects instruction checked scalar.machine).2]
    exact related.bytes
  | memory load size rt rn mode plain =>
    apply memory_bytes (FrameByte run) source.machine scalar.machine load size rt rn mode plain
      (memory_addresses allKeys source.machine scalar.machine related.data related.stack load size rt rn mode inputs) related.bytes
    intro store
    subst load
    exact store_payload allKeys source.machine scalar.machine related.data related.stack size rt rn mode inputs

#print axioms initial_mirror
#print axioms mirror_step
end SDscan.Split.Line.Empty
