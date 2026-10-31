import SDscan.Split.HelperIdent.TypeTrace

/-! [inferred] Initialize descriptor types from the canonical entry and
uninitialized private frame, then expose them on the frozen source path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — source context is a derived conclusion.
-/
namespace SDscan.Split.HelperIdent.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def environment (run : Run 0) : Environment := ⟨run.a,run.target.machine.x 30⟩

 theorem initial_homes (run : Run 0) : Homes (environment run) (Reference.state 0 run.a run.target) := by
  intro cell member initialized
  have bound := (metadata.2.1 cell member).1.2.1
  have nowrap := run.entry.frameNoWrap
  have numeric := SPromote.PrivateMemory.byte_toNat run.a.frames cell.1 25904 nowrap (by omega)
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 cell.1) := by
    change run.a.frames.toNat ≤ _ ∧ _ < run.a.frames.toNat+25904
    rw [numeric]
    omega
  have contract := Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry
  have uninitialized := SClean.Split.Memory.Source.entry_frame_uninitialized run.a _ contract _ inside
  change entryInitialized lexerS3 run.a (run.a.frames+BitVec.ofNat 64 cell.1) = true at initialized
  rw [uninitialized] at initialized
  contradiction

 theorem initial_registers (run : Run 0) :
    Registers (environment run) (row 0) (Reference.state 0 run.a run.target).machine := by
  intro q
  by_cases zero : regType (row 0) q.val = 0
  · rw [zero]; trivial
  · have pair := reg_member (row 0) q.val zero
    have allowed := metadata.2.2.2.2 _ pair
    rcases allowed with first | second | link
    · have name : q.val = 0 := congrArg Prod.fst first
      have tag : regType (row 0) q.val = 1 := congrArg Prod.snd first
      have reg : q = 0 := Fin.ext name
      rw [tag,reg]
      change run.target.machine.x 0 = run.a.source
      exact run.machine.2.2.1
    · have name : q.val = 1 := congrArg Prod.fst second
      have tag : regType (row 0) q.val = 2 := congrArg Prod.snd second
      have reg : q = 1 := Fin.ext name
      rw [tag,reg]
      change run.target.machine.x 1 = BitVec.ofNat 64 run.a.n
      exact run.machine.2.2.2.1
    · have name : q.val = 30 := congrArg Prod.fst link
      have tag : regType (row 0) q.val = 100 := congrArg Prod.snd link
      have reg : q = 30 := Fin.ext name
      rw [tag,reg]
      rfl

 theorem initial (run : Run 0) : At (environment run) 0 (Reference.state 0 run.a run.target) := by
  refine ⟨by decide,metadata.2.2.2.1,rfl,?_,?_,initial_registers run,initial_homes run⟩
  · exact run.entry.pc
  · exact run.machine.2.2.2.2.2.2.2.2

 theorem host_outside (run : Run 0) (index : Nat) (bound : index < 4359) :
    run.a.imageBase+BitVec.ofNat 64 (4*index) ≠ run.target.machine.x 30 := by
  have entry := Reference.artifact 0 run.a run.target run.entry
  have sourceEntry : ArtifactEntryFor lexerS3 SShape.shapedImage.toArtifact run.a
      (Reference.state 0 run.a run.target) := entry
  intro equal
  have code := Word.codePC_index lexerS3 SShape.shapedImage run.a SShape.shaped_placement sourceEntry.aligned
    (by rw [←sourceEntry.extent]; exact sourceEntry.noWrap) index (by rw [SShape.DecodeFacts.instruction_count]; exact bound)
  rw [equal] at code
  exact sourceEntry.returnOutside code.2.1

 theorem typed_source (run : Run 0) (code : List Instr) (source : SourcePath run code) :
    TypedPath (environment run) code (Reference.state 0 run.a run.target) :=
  trace (environment run) code (Reference.state 0 run.a run.target) 0 (initial run) run.entry.frameNoWrap
    (host_outside run) source.located source.safe source.scope

#print axioms initial
#print axioms typed_source
end SDscan.Split.HelperIdent.Typing
