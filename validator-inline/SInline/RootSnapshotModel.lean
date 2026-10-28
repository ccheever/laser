import SInline.RootStageBlocks
import SInline.ExtendReadStores
import S4Shape.V2.RootJoint.SnapshotExec

-- @ref LLP 0002.003#118-s4-the-route — pair live-to-saved record reads and writes using initialized public bytes, independent of private cells.
namespace SInline.RootSnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit Snapshot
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

private theorem variant_level_lookup (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (saved : Bool) :
    StoreLookupSound inlineProgram a d.frame (levelLookup a saved) := by
  let area : Recovery.Area := if saved then .saved else .levels
  have descriptor : d.frame.buffer (Recovery.areaBuffer a area).name = .ok (Recovery.areaBuffer a area) := by
    have source := (Recovery.area_facts buffers area).descriptor
    cases saved <;> exact (pair.buffers _ (by simp [area,Recovery.areaBuffer])).symm.trans source
  have facts := RecordMemoryLockstep.facts_at_frame (Recovery.area_facts buffers area) descriptor
  have original := (Recovery.recordLookup_sound facts).stores
  have sound : StoreLookupSound inlineProgram a d.frame (Recovery.recordLookup (Recovery.areaBuffer a area) (Recovery.areaLayout area)) :=
    ⟨original.address,original.allowed,original.immutable⟩
  refine ⟨?_,?_,?_⟩
  · intro st buf idx field i b fld addr evaluated run
    exact sound.address st buf idx field i b fld addr evaluated (level_success saved run)
  · intro st buf i field b fld addr site run
    exact sound.allowed st buf i field b fld addr site (level_success saved run)
  · intro st buf i field b fld addr value run typed
    exact sound.immutable st buf i field b fld addr value (level_success saved run) typed

theorem variant_lookup (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    StoreLookupSound inlineProgram a d.frame (copyLookup a) := by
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

theorem variant_lengths (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (name : Name) :
    Sound (copyLengths name) (Showcase.FragmentV1.eval d.frame d.state (.len name)) := by
  intro value supplied
  unfold copyLengths at supplied
  split at supplied
  next names =>
    rcases names with rfl | rfl
    · cases supplied
      have descriptor := (pair.buffers "levels" (by simp)).symm.trans (level_buffer buffers false)
      change d.frame.buffer "levels" = .ok (levelBuffer a false) at descriptor
      simp [Showcase.FragmentV1.eval,descriptor,levelBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · cases supplied
      have descriptor := (pair.buffers "saved" (by simp)).symm.trans (level_buffer buffers true)
      change d.frame.buffer "saved" = .ok (levelBuffer a true) at descriptor
      simp [Showcase.FragmentV1.eval,descriptor,levelBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl
  next absent => contradiction


 theorem body_exec (a : EntryInput) (model : Showcase.FragmentV1.State) (i : Nat) (env : Symbolic.Env)
    (inside : i < 5793) (hj : Symbolic.read env "j@6629" = .ok (u64 i))
    (hi : Symbolic.read env "$rangeCursor170" = .ok (u64 i))
    (initIndent : initializedRange model (levelAddress a false i 0) 8 = true)
    (initAttr : initializedRange (copyIndent a model i) (levelAddress a false i 8) 1 = true) :
    execTracked (readStoreAtom (copyLookup a) inlineRoot.locals Structural.keep copyLengths)
      inlineRoot.locals Structural.keep copyLengths (env,model) SnapshotCopy.body =
      .ok ((bodyOut a model i env,copyModel a model i),none) :=
  ExtendReadStores.readStores (copyLookup a) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    Structural.keep copyLengths SnapshotCopy.body (env,model) _ none
    (S4Shape.V2.RootJoint.SnapshotCopy.body_exec a model i env inside hj hi initIndent initAttr)

#print axioms variant_lookup
#print axioms body_exec
end SInline.RootSnapshotCopy
