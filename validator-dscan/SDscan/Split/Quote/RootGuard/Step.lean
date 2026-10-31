import SDscan.Split.Quote.RootGuard.Actual

/-! [inferred] Advance the real root guard, LF cursor and trim arguments.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the trimmed-line inputs from actual root control.
-/
namespace SDscan.Split.Quote.RootGuard
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem step (run : Run 2) (flow : SourceFlowInvariant run) (stores : SourceN.StoreInvariant run)
    (state : FragmentV1Machine.State) (i : Nat) (reached : SourceReachable run state) (ib : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : Facts run state) :
    Facts run (Word.exec (Dead.code i) state) := by
  intro j jb afterPC
  have edge := source_edge_of_flow run flow state i j reached ib jb pc afterPC
  have predicates := edge_facts i j ib edge
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · intro wanted
    have shape := predicates.1 wanted
    have actual : Dead.code i = .memory true .x 0 6 (.offset 0x4a40) := by
      rcases shape with ⟨rfl,_⟩ | ⟨rfl,_⟩
      · exact code68
      · exact code110
    have bounds : 68 ≤ i ∧ i ≤ 113 := by rcases shape with ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> omega
    have value : (Word.exec (Dead.code i) state).machine.x 0 = word run state := by
      rw [actual]
      simpa only [show Recipe.reg (0 : Fin 31) = (0 : Reg) from rfl] using load_value run state (reached.frame run state) 0
    exact value.trans (word_frame run state i reached bounds.1 bounds.2).symm
  · intro at70
    subst j
    have same := predicates.2.1 rfl
    subst i
    have snapshot := (before 69 (by decide) pc).1 (Or.inl rfl)
    have kept : (Word.exec (Dead.code 69) state).machine.x 9 = state.machine.x 9 := by rw [code69]; rfl
    rw [flags69,word_frame run state 69 reached (by decide) (by decide),kept,snapshot]
  · intro region
    rcases predicates.2.2.1 region with ⟨rfl,rfl⟩ | earlier
    · have flags := (before 70 (by decide) pc).2.1 rfl
      have next : (Arm64.exec (.branchCond 2 0xd40) state.machine).pc = state.machine.pc+4 := by
        have actual := afterPC
        rw [code70] at actual
        exact actual.trans (by rw [pc]; bv_omega)
      have condition := fallthrough_false state.machine 2 0xd40 (by decide) next
      rw [flags] at condition
      have flagRule := condition2 (word run state) (state.machine.x 9)
      simp only [BitVec.ofNat_eq_ofNat] at condition
      rw [flagRule] at condition
      have less : (word run state).toNat < (state.machine.x 9).toNat := by
        simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not] at condition
        omega
      have length := SourceN.root_length_bound run flow stores state reached 70 (by decide) SourceN.root9.1 pc
      rw [word_frame run state 70 reached (by decide) (by decide)]
      omega
    · rw [word_frame run state i reached (by dsimp [posRegion] at earlier; omega) (by dsimp [posRegion] at earlier; omega)]
      exact (before i ib pc).2.2.1 earlier
  · intro region
    rcases predicates.2.2.2.1 region with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨earlier,preserved⟩
    · rw [code75]
      have value := load_value run state (reached.frame run state) (13 : Fin 31)
      have loaded : (Word.exec (.memory true .x 13 6 (.offset 0x4a40)) state).machine.x 13 = word run state := by
        simpa only [show Recipe.reg (13 : Fin 31) = (13 : Reg) from rfl] using value
      rw [loaded]
      exact (before 75 (by decide) pc).2.2.1 (by constructor <;> decide)
    · rw [cursor82]
      have strict := (before 82 (by decide) pc).2.2.2.2.1 (by constructor <;> decide)
      have length := SourceN.root_length_bound run flow stores state reached 82 (by decide) n9_at82 pc
      bv_omega
    · change ((Arm64.exec (Dead.code i) state.machine).x 13).toNat ≤ _
      rw [preserves13_sound _ preserved state.machine]
      exact (before i ib pc).2.2.2.1 earlier
  · intro region
    rcases predicates.2.2.2.2.1 region with ⟨rfl,rfl⟩ | ⟨earlier,thirteen,nine⟩
    · have flags := (before 77 (by decide) pc).2.2.2.2.2 rfl
      have next : (Arm64.exec (.branchCond 2 28) state.machine).pc = state.machine.pc+4 := by
        have actual := afterPC
        rw [code77] at actual
        exact actual.trans (by rw [pc]; bv_omega)
      have condition := fallthrough_false state.machine 2 28 (by decide) next
      rw [flags] at condition
      have flagRule := condition2 (state.machine.x 13) (state.machine.x 9)
      simp only [BitVec.ofNat_eq_ofNat] at condition
      rw [flagRule] at condition
      have less : (state.machine.x 13).toNat < (state.machine.x 9).toNat := by
        simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not] at condition
        omega
      rw [code77]
      exact less
    · change ((Arm64.exec (Dead.code i) state.machine).x 13).toNat < ((Arm64.exec (Dead.code i) state.machine).x 9).toNat
      rw [preserves13_sound _ thirteen state.machine,preserves9_sound _ nine state.machine]
      exact (before i ib pc).2.2.2.2.1 earlier
  · intro at77
    subst j
    have same := predicates.2.2.2.2.2 rfl
    subst i
    have kept13 : (Word.exec (Dead.code 76) state).machine.x 13 = state.machine.x 13 := by rw [code76]; rfl
    have kept9 : (Word.exec (Dead.code 76) state).machine.x 9 = state.machine.x 9 := by rw [code76]; rfl
    rw [flags76,kept13,kept9]

theorem source_facts (run : Run 2) (flow : SourceFlowInvariant run) (stores : SourceN.StoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state) : Facts run state := by
  apply source_reachable_induction run (Facts run) ?_ ?_ state reached
  · intro i bound pc
    have same : 0 = i := source_pc_injective _ 0 i (by decide) bound ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    simp [posRegion,cursorRegion,strictRegion]
  · intro state i reached bound pc safe before
    exact step run flow stores state i reached bound pc before

theorem trim_start (run : Run 2) (flow : SourceFlowInvariant run) (stores : SourceN.StoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*111)) : (state.machine.x 0).toNat ≤ run.a.n := by
  have facts := source_facts run flow stores state reached 111 (by decide) pc
  rw [facts.1 (Or.inr rfl)]
  exact facts.2.2.1 (by constructor <;> decide)

theorem trim_end (run : Run 2) (flow : SourceFlowInvariant run) (stores : SourceN.StoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*112)) : (state.machine.x 13).toNat ≤ run.a.n :=
  (source_facts run flow stores state reached 112 (by decide) pc).2.2.2.1 (by constructor <;> decide)

#print axioms trim_start
#print axioms trim_end
end SDscan.Split.Quote.RootGuard
