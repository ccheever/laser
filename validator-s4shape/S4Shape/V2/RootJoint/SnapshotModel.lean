import S4Shape.V2.RootJoint.SnapshotCode
import S4Shape.V2.RootMemory.RecordByteLockstep

-- @ref LLP 0002.003#118-s4-the-route — pair live-to-saved record reads and writes using initialized public bytes, independent of private cells.
namespace S4Shape.V2.RootJoint.SnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem level_success (saved : Bool) (run : levelLookup a saved buf i field = .ok (b,fld,addr)) :
    Recovery.recordLookup (Recovery.areaBuffer a (if saved then .saved else .levels)) (Recovery.areaLayout (if saved then .saved else .levels)) buf i field = .ok (b,fld,addr) := by
  unfold levelLookup at run
  split at run
  next selected =>
    obtain ⟨found,foundEq,run⟩ := bind_ok.mp run
    have found' : levelLayout.fields.find? (·.name == field) = some found := by
      cases eq : levelLayout.fields.find? (·.name == field) <;> simp_all [Option.toExcept]
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl,rfl⟩
    have foundR : Recovery.levelLayout.fields.find? (·.name == field) = some found := found'
    cases saved <;> simp only [levelName,Bool.false_eq_true,Bool.true_eq,↓reduceIte] at selected
    all_goals simp [Recovery.recordLookup,Recovery.areaBuffer,Recovery.areaLayout,selected,foundR,
      levelName,levelBuffer,levelBase,levelAddress,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl
  next absent => contradiction

private theorem variant_level_lookup (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c d) (saved : Bool) :
    StoreLookupSound shapeProgram a d.frame (levelLookup a saved) := by
  let area : Recovery.Area := if saved then .saved else .levels
  have descriptor : d.frame.buffer (Recovery.areaBuffer a area).name = .ok (Recovery.areaBuffer a area) := by
    have source := (Recovery.area_facts buffers area).descriptor
    cases saved <;> exact (pair.buffers _ (by simp [area,Recovery.areaBuffer])).symm.trans source
  have facts := RecordMemoryLockstep.facts_at_frame (Recovery.area_facts buffers area) descriptor
  have sound := (RecordMemoryLockstep.program_transport (Recovery.recordLookup_sound facts)).stores
  refine ⟨?_,?_,?_⟩
  · intro st buf idx field i b fld addr evaluated run
    exact sound.address st buf idx field i b fld addr evaluated (level_success saved run)
  · intro st buf i field b fld addr site run
    exact sound.allowed st buf i field b fld addr site (level_success saved run)
  · intro st buf i field b fld addr value run typed
    exact sound.immutable st buf i field b fld addr value (level_success saved run) typed

theorem variant_lookup (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c d) :
    StoreLookupSound shapeProgram a d.frame (copyLookup a) := by
  have levels := variant_level_lookup buffers pair false
  have saved := variant_level_lookup buffers pair true
  refine ⟨?_,?_,?_⟩
  · intro st buf idx field i b fld addr evaluated run
    unfold copyLookup at run
    split at run
    · exact levels.address st buf idx field i b fld addr evaluated run
    · exact saved.address st buf idx field i b fld addr evaluated run
  · intro st buf i field b fld addr site run
    unfold copyLookup at run
    split at run
    · exact levels.allowed st buf i field b fld addr site run
    · exact saved.allowed st buf i field b fld addr site run
  · intro st buf i field b fld addr value run typed
    unfold copyLookup at run
    split at run
    · exact levels.immutable st buf i field b fld addr value run typed
    · exact saved.immutable st buf i field b fld addr value run typed

theorem variant_lengths (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c d) (name : Name) :
    Sound (copyLengths name) (Showcase.FragmentV1.eval d.frame d.state (.len name)) := by
  intro value supplied
  unfold copyLengths at supplied
  split at supplied
  next names =>
    rcases names with rfl | rfl
    · cases supplied
      have descriptor := (pair.buffers "levels" (by simp)).symm.trans (level_buffer buffers false)
      simp [Showcase.FragmentV1.eval,descriptor,levelBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · cases supplied
      have descriptor := (pair.buffers "saved" (by simp)).symm.trans (level_buffer buffers true)
      simp [Showcase.FragmentV1.eval,descriptor,levelBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl
  next absent => contradiction

theorem indent_equal (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d) (index : i < 5793) :
    PublicEqual (Public a) {c with state := copyIndent a c.state i} {d with state := copyIndent a d.state i} := by
  have value := RecordByteLockstep.indent buffers same .levels i index
  have stored := StoreLockstep.store_public_equal same (levelBuffer a true) (levelBuffer a true)
    indentField (levelAddress a true i 0) (indentField.ty.read c.state.mem (levelAddress a false i 0))
    ⟨"lexer.lsr",245,7,[]⟩ ⟨"lexer.lsr",245,7,[]⟩
  change indentField.ty.read c.state.mem (levelAddress a false i 0) =
    indentField.ty.read d.state.mem (levelAddress a false i 0) at value
  simpa only [copyIndent,PublicEqual,storedState,recordAccess,State.markInitialized,value] using stored

theorem iteration_equal (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d) (index : i < 5793) :
    PublicEqual (Public a) {c with state := copyModel a c.state i} {d with state := copyModel a d.state i} := by
  have first := indent_equal buffers same index
  have value := RecordByteLockstep.attributes buffers first .levels i index
  have stored := StoreLockstep.store_public_equal first (levelBuffer a true) (levelBuffer a true)
    attrField (levelAddress a true i 8) (attrField.ty.read (copyIndent a c.state i).mem (levelAddress a false i 8))
    ⟨"lexer.lsr",246,7,[]⟩ ⟨"lexer.lsr",246,7,[]⟩
  change attrField.ty.read (copyIndent a c.state i).mem (levelAddress a false i 8) =
    attrField.ty.read (copyIndent a d.state i).mem (levelAddress a false i 8) at value
  simpa only [copyModel,PublicEqual,storedState,recordAccess,State.markInitialized,value] using stored

#print axioms variant_lookup
#print axioms iteration_equal
end S4Shape.V2.RootJoint.SnapshotCopy
