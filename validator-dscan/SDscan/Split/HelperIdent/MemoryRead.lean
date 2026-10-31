import SDscan.Split.HelperIdent.MemoryFootprints

/-! [inferred] Actual source load footprints select either shared bytes or
an explicitly live byte-at home. Helper-frame loads are excluded outside the
caller macro by the checked contextual CFG.
-- @ref LLP 0002.003#34-producers — retain both value and initialization agreement for every unchanged load.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem nonframe_events (run : Run 0) (s : FragmentV1Machine.State) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (nonframe : rn ≠ 6) (scope : FrameScope.Primitive run.a.frames (.memory load size rt rn mode) s) :
    FrameScope.Classified run.a.frames ⟨load,(Arm64.address s.machine rn mode).1,size.bytes⟩ := by
  have events : ∀ event ∈ Lower.accesses (.memory load size rt rn mode) s.machine, FrameScope.Classified run.a.frames event := by
    unfold FrameScope.Primitive at scope
    split at scope
    · rename_i same
      exact False.elim (nonframe (Instr.memory.inj same).2.2.2.1)
    · exact scope
  exact events _ (by rw [memory_accesses]; exact List.mem_singleton_self _)

theorem memory_read_pair (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Pair run index source target) (f : Facts index) (notGate : gate index = false) (notAt : atCall index = false)
    (size : Size) (rt rn : Reg) (mode : Address) (instruction : Typing.instruction index = .memory true size rt rn mode)
    (scope : FrameScope.Primitive run.a.frames (.memory true size rt rn mode) source)
    (reads : ReadScope.Primitive run.a (.memory true size rt rn mode) source) :
    ReadPair source target (Arm64.address source.machine rn mode).1 size.bytes := by
  by_cases frame : rn = 6
  · subst rn
    have form := ordinary_form index f notGate notAt
    simp only [ordinaryForm,instruction,Bool.and_eq_true] at form
    have frameForm := form.2.2
    simp only [↓reduceIte] at frameForm
    cases mode <;> simp only at frameForm <;> try contradiction
    rename_i offset
    have info := of_decide_eq_true frameForm
    have sizeEq : size = .x := info.1
    subst size
    have liveOrOutside : offset.toNat ∈ (row index).homes ∨ offset.toNat ∉ ignoredSlots := by
      by_cases ignored : offset.toNat ∈ ignoredSlots
      · have range := ignored_ranges offset.toNat ignored
        have homeMember : offset.toNat ∈ privateHomes := by
          rcases range with atFrame | helper
          · exact info.2.2.2.2 atFrame
          · exact False.elim (info.2.2.2.1 helper)
        apply Or.inl
        apply f.homeUsesLive offset.toNat
        simp only [homeUses,notGate,notAt,Bool.false_eq_true,↓reduceIte,instruction]
        change offset.toNat ∈ (if offset.toNat ∈ privateHomes then [offset.toNat] else [])
        rw [if_pos homeMember]
        exact List.mem_singleton_self _
      · exact Or.inr ignored
    have result := frame_read run index source target pair offset.toNat info.2.1 info.2.2.1 liveOrOutside
    change ReadPair source target (source.machine.x 6+offset) 8
    rw [pair.sourceBase]
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using result
  · have classified := nonframe_events run source true size rt rn mode frame scope
    have domain : ∀ byte, byte < size.bytes → ReadScope.ByteDomain run.a ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 byte) := by
      simpa only [ReadScope.Primitive,frame,↓reduceIte] using reads
    apply common_read run index source target pair _ _
    intro byte bound
    exact ⟨domain byte bound,classified_outside run.a run.entry.frameNoWrap _ classified byte bound⟩

#print axioms memory_read_pair
end SDscan.Split.HelperIdent.Contextual
