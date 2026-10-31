import SDscan.Split.Line.HomeInitialized

/-! [inferred] Actual returning predecessor prefixes initialize the extra
descriptor read, including an entry where the scalar bound check would exit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive home-read permission before the vector replacement.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem home_permission (a : EntryInput) (state : FragmentV1Machine.State)
    (regions : state.entry.regions = entryRegions lexerS3 a)
    (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (base : state.machine.x 6 = a.frames)
    (initialized : ∀ i, i < 8 → state.initialized (a.frames+19616+BitVec.ofNat 64 i) = true) :
    AccessAllowed state ⟨true,state.machine.readX 6 true+19616,8⟩ := by
  have actual : state.machine.readX 6 true = a.frames := by
    simpa +decide [Arm64.State.readX] using base
  rw [actual]
  let region := privateFrameRegion lexerS3 a
  have address : (a.frames+19616).toNat = a.frames.toNat+19616 := Lower.add_toNat a.frames 19616 (by omega)
  refine ⟨?_,region,?_,?_,?_,?_,?_⟩
  · change (a.frames+19616).toNat+8 ≤ 2^64
    rw [address]; omega
  · rw [regions]; exact privateFrameRegion_mem lexerS3 a
  · exact nowrap
  · change a.frames.toNat ≤ (a.frames+19616).toNat
    rw [address]; omega
  · change (a.frames+19616).toNat+8 ≤ a.frames.toNat+25904
    rw [address]; omega
  · exact initialized

theorem source_home_permission (run : Run 3) (trace : SourceTrace run) (headCode rest : List Instr)
    (split : trace.code = headCode++rest)
    (pc : (Word.execute headCode (Reference.state 3 run.a run.target)).machine.pc = run.a.imageBase+304) :
    AccessAllowed (Word.execute headCode (Reference.state 3 run.a run.target))
      ⟨true,(Word.execute headCode (Reference.state 3 run.a run.target)).machine.readX 6 true+19616,8⟩ := by
  have facts := prefix_facts run trace headCode rest split
  exact home_permission run.a _ facts.source.regions run.entry.frameNoWrap facts.base
    (descriptor_initialized run trace headCode rest split pc)

#print axioms source_home_permission
end SDscan.Split.Line
