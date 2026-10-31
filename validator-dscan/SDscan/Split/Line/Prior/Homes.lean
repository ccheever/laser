import SDscan.Split.Line.Prior.Ghosts
import SDscan.Split.Line.ScalarTyping.Initial

/-! [inferred] At every scalar-matched before-3 prefix, initialized source
descriptors and n+64 homes have their actual canonical values.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover first preceding scan descriptors from real predecessor bytes and ghosts.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem source_homes (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (remaining : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace remaining source) (path : Path run history.headCode (Reference.state 3 run.a run.target))
    (related : Mirror run source scalar) (cursor : Empty.ScalarCursor old history.headCode scalar) :
    ScalarTyping.Typing.Homes (ScalarTyping.Typing.environment old) source := by
  have ghosts := at_prefix_ghosts run trace old input entry remaining source scalar history path cursor
  have homes := ScalarTyping.Typing.prefix_homes old history.headCode cursor.remaining cursor.split
  rw [←cursor.atState] at homes
  intro cell member initialized
  have targetInitialized : scalar.initialized (old.a.frames+BitVec.ofNat 64 cell.1) = true := by
    rw [←ghosts]
    exact initialized
  have value := homes cell member targetInitialized
  have bounds := (ScalarTyping.Typing.metadata.2.1 cell member).1
  have same : source.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 cell.1) 8 =
      scalar.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 cell.1) 8 := by
    apply read_equal
    intro byte small
    apply related.bytes
    apply Or.inl
    refine ⟨cell.1+byte,by omega,?_⟩
    rw [input,BitVec.add_assoc,←BitVec.ofNat_add]
  change ScalarTyping.Typing.Tag (ScalarTyping.Typing.environment old) cell.2
    (source.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 cell.1) 8)
  rw [same]
  exact value

theorem source_homes_at_prefix (run : Run 3) (trace : SourceTrace run)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (path : Path run history.headCode (Reference.state 3 run.a run.target)) :
    ∃ old : SShape.Run, old.a = run.a ∧ old.target = Baseline.scalar run ∧
      ScalarTyping.Typing.Homes (ScalarTyping.Typing.environment old) source := by
  obtain ⟨old,input,entry⟩ := Baseline.witness run
  obtain ⟨scalar,cursor,related,_links⟩ := at_prefix run trace old input entry remaining source history path
  exact ⟨old,input,entry,source_homes run trace old input entry remaining source scalar history path related cursor⟩

theorem descriptor_slots : ScalarTyping.Typing.proposal.slots.contains (8424,1) = true ∧
    ScalarTyping.Typing.proposal.slots.contains (18376,1) = true ∧
    ScalarTyping.Typing.proposal.slots.contains (8432,3) = true ∧
    ScalarTyping.Typing.proposal.slots.contains (18384,3) = true := by decide +kernel

theorem descriptor (run : Run 3) (trace : SourceTrace run)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (path : Path run history.headCode (Reference.state 3 run.a run.target)) (offset : Nat)
    (slot : offset = 8424 ∨ offset = 18376)
    (initialized : source.initialized (run.a.frames+BitVec.ofNat 64 offset) = true) :
    source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = run.a.source := by
  obtain ⟨old,input,_entry,homes⟩ := source_homes_at_prefix run trace remaining source history path
  have member : (offset,1) ∈ ScalarTyping.Typing.proposal.slots := by
    rcases slot with rfl | rfl
    · exact List.contains_iff_mem.mp descriptor_slots.1
    · exact List.contains_iff_mem.mp descriptor_slots.2.1
  have initializedOld : source.initialized (old.a.frames+BitVec.ofNat 64 offset) = true := by rw [input]; exact initialized
  have value := homes (offset,1) member initializedOld
  change source.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 offset) 8 = old.a.source at value
  simpa only [input] using value

theorem capacity (run : Run 3) (trace : SourceTrace run)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (path : Path run history.headCode (Reference.state 3 run.a run.target)) (offset : Nat)
    (slot : offset = 8432 ∨ offset = 18384)
    (initialized : source.initialized (run.a.frames+BitVec.ofNat 64 offset) = true) :
    source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = BitVec.ofNat 64 (run.a.n+64) := by
  obtain ⟨old,input,_entry,homes⟩ := source_homes_at_prefix run trace remaining source history path
  have member : (offset,3) ∈ ScalarTyping.Typing.proposal.slots := by
    rcases slot with rfl | rfl
    · exact List.contains_iff_mem.mp descriptor_slots.2.2.1
    · exact List.contains_iff_mem.mp descriptor_slots.2.2.2
  have initializedOld : source.initialized (old.a.frames+BitVec.ofNat 64 offset) = true := by rw [input]; exact initialized
  have value := homes (offset,3) member initializedOld
  change source.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 offset) 8 = BitVec.ofNat 64 (old.a.n+64) at value
  simpa only [input] using value

#print axioms descriptor
#print axioms capacity
end SDscan.Split.Line.Prior
