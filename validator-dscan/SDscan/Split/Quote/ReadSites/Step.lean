import SDscan.Split.Quote.ReadSites.Actual

/-! [inferred] Preserve ordinary and escaped cursor guards on actual source
prefixes, and recover the real descriptors at each quoted byte load.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — quote dispatch reads remain justified after the local scan substitution.
-/
namespace SDscan.Split.Quote.ReadSites
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem taken_true (state : Arm64.State) (cond : BitVec 4) (off : Addr) (different : off ≠ 4)
    (next : (Arm64.exec (.branchCond cond off) state).pc = state.pc+off) : Arm64.condition state.flags cond = true := by
  cases chosen : Arm64.condition state.flags cond
  · simp only [Arm64.exec,chosen,Bool.false_eq_true,ite_false] at next
    have same : off = 4 := by bv_omega
    contradiction
  · rfl

theorem step (run : Run 2) (stores : MemoryPremises.Stores run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (ib : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : Facts run state) : Facts run (Word.exec (Dead.code i) state) := by
  intro j jb afterPC
  have edge := source_edge_of_flow run (MemoryPremises.source_flow run stores) state i j reached ib jb pc afterPC
  have predicates := edge_facts i j ib edge
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · intro wanted
    rcases predicates.1 wanted with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
    · rw [code78] at safe ⊢
      simpa only [BitVec.ofNat_eq_ofNat] using source_load run stores state reached 0x4ca0 (by simp [sourceHomes]) safe
    · rw [code3671] at safe ⊢
      simpa only [BitVec.ofNat_eq_ofNat] using source_load run stores state reached 0x47c8 (by simp [sourceHomes]) safe
    · rw [code3690] at safe ⊢
      simpa only [BitVec.ofNat_eq_ofNat] using source_load run stores state reached 0x47c8 (by simp [sourceHomes]) safe
  · intro wanted
    rcases predicates.2.1 wanted with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
    · rw [code3669]
      exact compare_flags state
    · rw [code3684]
      exact compare_flags state
  · intro region
    rcases predicates.2.2.1 region with ⟨rfl,rfl⟩ | ⟨earlier,eleven,nine⟩
    · have flags := (before 3670 (by decide) pc).2.1 (Or.inl rfl)
      have next : (Arm64.exec (.branchCond 2 196) state.machine).pc = state.machine.pc+4 := by
        have actual := afterPC
        rw [code3670] at actual
        exact actual.trans (by rw [pc]; bv_omega)
      have condition := RootGuard.fallthrough_false state.machine 2 196 (by decide) next
      rw [flags] at condition
      simp only [BitVec.ofNat_eq_ofNat] at condition
      rw [condition2] at condition
      have strict : (state.machine.x 11).toNat < (state.machine.x 9).toNat := by
        simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not] at condition
        omega
      rw [code3670]
      exact strict
    · change ((Arm64.exec (Dead.code i) state.machine).x 11).toNat < ((Arm64.exec (Dead.code i) state.machine).x 9).toNat
      rw [preserves11_sound _ eleven state.machine,preserves9_sound _ nine state.machine]
      exact (before i ib pc).2.2.1 earlier
  · intro region
    rcases predicates.2.2.2.1 region with ⟨rfl,rfl⟩ | ⟨earlier,eleven,nine⟩
    · have strict := (before 3675 (by decide) pc).2.2.1 (by constructor <;> decide)
      have value := (before 3675 (by decide) pc).2.2.2.2.2 rfl
      have kept9 : (Word.exec (Dead.code 3675) state).machine.x 9 = state.machine.x 9 := by rw [code3675]; rfl
      rw [cursor_value,kept9,value]
      bv_omega
    · change ((Arm64.exec (Dead.code i) state.machine).x 11).toNat ≤ ((Arm64.exec (Dead.code i) state.machine).x 9).toNat
      rw [preserves11_sound _ eleven state.machine,preserves9_sound _ nine state.machine]
      exact (before i ib pc).2.2.2.1 earlier
  · intro region
    rcases predicates.2.2.2.2.1 region with ⟨rfl,rfl⟩ | ⟨earlier,eleven,nine⟩
    · have flags := (before 3685 (by decide) pc).2.1 (Or.inr rfl)
      have upper := (before 3685 (by decide) pc).2.2.2.1 (by constructor <;> decide)
      have next : (Arm64.exec (.branchCond 1 20) state.machine).pc = state.machine.pc+20 := by
        have actual := afterPC
        rw [code3685] at actual
        exact actual.trans (by rw [pc]; bv_omega)
      have condition := taken_true state.machine 1 20 (by decide) next
      rw [flags] at condition
      simp only [BitVec.ofNat_eq_ofNat] at condition
      rw [condition1] at condition
      have different : state.machine.x 11 ≠ state.machine.x 9 := by
        intro same
        rw [same,BEq.rfl,Bool.not_true] at condition
        contradiction
      have numeric : (state.machine.x 11).toNat ≠ (state.machine.x 9).toNat := by
        intro equal
        exact different (BitVec.eq_of_toNat_eq equal)
      rw [code3685]
      change (state.machine.x 11).toNat < (state.machine.x 9).toNat
      omega
    · change ((Arm64.exec (Dead.code i) state.machine).x 11).toNat < ((Arm64.exec (Dead.code i) state.machine).x 9).toNat
      rw [preserves11_sound _ eleven state.machine,preserves9_sound _ nine state.machine]
      exact (before i ib pc).2.2.2.2.1 earlier
  · intro wanted
    subst j
    have same := predicates.2.2.2.2.2 rfl
    subst i
    have kept11 : (Word.exec (Dead.code 3674) state).machine.x 11 = state.machine.x 11 := by rw [code3674]; rfl
    rw [advance_value,kept11]

theorem source_facts (run : Run 2) (stores : MemoryPremises.Stores run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : Facts run state := by
  apply source_reachable_induction run (Facts run) ?_ ?_ state reached
  · intro i bound pc
    have same : 0 = i := source_pc_injective _ 0 i (by decide) bound ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    simp [strictRegion,weakRegion,escapeRegion]
  · intro state i reached bound pc safe before
    exact step run stores state i reached bound pc safe before

#print axioms source_facts
end SDscan.Split.Quote.ReadSites
