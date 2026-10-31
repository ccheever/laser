import SDscan.Split.Line.Fetch

/-! [inferred] Source permission is stable under every instruction prefix:
the entry snapshot is fixed and initialized bytes can only accumulate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove unaligned 16-byte permission from the canonical padded source region.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure SourceArea (a : EntryInput) (state : FragmentV1Machine.State) : Prop where
  regions : state.entry.regions = entryRegions lexerS3 a
  nowrap : (Contract.sourceRegion a).NoWrap
  initialized : ∀ i, i < a.n+64 → state.initialized (a.source+BitVec.ofNat 64 i) = true

theorem source_area_initial (run : Run 3) : SourceArea run.a run.target := by
  refine ⟨?_,Contract.source_noWrap run.a run.memory run.contract,?_⟩
  · rw [run.entry.canonical]; rfl
  · exact Contract.source_initialized (after 3) run.a run.memory run.target run.contract run.machine

theorem SourceArea.execute (a : EntryInput) (state : FragmentV1Machine.State) (area : SourceArea a state)
    (code : List Arm64.Instr) : SourceArea a (Word.execute code state) := by
  refine ⟨by simpa only [Word.execute_entry] using area.regions,area.nowrap,?_⟩
  intro i bound
  exact Word.execute_initialized code state _ (area.initialized i bound)

theorem source_permission (a : EntryInput) (state : FragmentV1Machine.State) (area : SourceArea a state)
    (offset width : Nat) (positive : 0 < width) (bound : offset+width ≤ a.n+64) :
    AccessAllowed state ⟨true,a.source+BitVec.ofNat 64 offset,width⟩ := by
  have nowrap := area.nowrap
  change a.source.toNat+(a.n+64) ≤ 2^64 at nowrap
  have base : (a.source+BitVec.ofNat 64 offset).toNat = a.source.toNat+offset :=
    Lower.add_toNat _ _ (by omega)
  refine ⟨?_,Contract.sourceRegion a,?_,area.nowrap,?_,?_,?_⟩
  · change (a.source+BitVec.ofNat 64 offset).toNat+width ≤ 2^64
    rw [base]; omega
  · rw [area.regions]; exact Contract.source_member a
  · change a.source.toNat ≤ (a.source+BitVec.ofNat 64 offset).toNat
    rw [base]; omega
  · change (a.source+BitVec.ofNat 64 offset).toNat+width ≤ a.source.toNat+(a.n+64)
    rw [base]; omega
  · change ∀ i, i < width → state.initialized ((a.source+BitVec.ofNat 64 offset)+BitVec.ofNat 64 i) = true
    intro i inside
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact area.initialized (offset+i) (by omega)

theorem source_vector_permission (a : EntryInput) (state : FragmentV1Machine.State)
    (area : SourceArea a state) (cursor : Nat) (inside : cursor ≤ a.n) :
    AccessAllowed state ⟨true,a.source+BitVec.ofNat 64 cursor,16⟩ :=
  source_permission a state area cursor 16 (by decide) (by omega)

theorem gap_ghost (offset : Nat) (bound : offset < 16) (state : FragmentV1Machine.State) :
    (Word.exec (instruction offset) state).initialized = state.initialized := by
  have noStore : ∀ state : Arm64.State, Arm64.Conformance.stores (instruction offset) state = [] := by
    have member := gap_member offset bound
    simp only [gapCode,List.mem_cons,List.not_mem_nil,or_false] at member
    generalize instruction offset = decoded at member ⊢
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals intro state; rfl
  funext address
  simp only [Word.exec,FragmentV1Machine.written,noStore,List.any_nil,Bool.or_false]


#print axioms source_vector_permission
end SDscan.Split.Line
