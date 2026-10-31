import SDscan.Split.Quote.SourceN.Step

/-! [inferred] A private bounded word with one physical defining store can
be proved by its real producer and framing, without a function-call summary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain actual numeric argument and result payloads.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def HomeStoreInvariant (run : Run 2) (homes : List Nat) : Prop := ∀ state i, SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames homes address bytes

def writesHome (home i : Nat) : Bool := match Dead.code i with
  | .memory false _ _ base (.offset off) => base == 6 && off == BitVec.ofNat 64 home
  | _ => false

def uniqueHomeCheck (home producer : Nat) : Bool := (List.range 4359).all fun i => decide (writesHome home i = true → i = producer)

theorem produced_home (run : Run 2) (flow : SourceFlowInvariant run) {homes : List Nat} (stores : HomeStoreInvariant run homes)
    (home producer : Nat) (member : home ∈ homes) (alignment : home%8 = 0) (extent : home+8 ≤ 25904)
    (q : Fin 31) (unique : uniqueHomeCheck home producer = true)
    (actualProducer : Dead.code producer = .memory false .x (Recipe.reg q) 6 (.offset (BitVec.ofNat 64 home)))
    (payload : ∀ state, SourceReachable run state → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*producer) → (state.machine.x q).toNat ≤ run.a.n) :
    ∀ state, SourceReachable run state → BoundHome run home state := by
  apply source_reachable_induction run (BoundHome run home) (BoundHome.initial run home extent) ?_
  intro state i reached bound pc safe before
  by_cases produced : i = producer
  · subst i
    rw [actualProducer]
    exact BoundHome.store run home state (reached.frame run state) q (payload state reached pc)
  · apply BoundHome.after_frame run home state _ before
    intro byte small
    apply home_slot_frame run.a.frames home state (Dead.code i) ?_ byte small
    by_cases direct : frameStore (Dead.code i) = true
    · obtain ⟨size,rt,off,actual⟩ := frame_store_form (Dead.code i) direct
      have present := SourceN.source_active run flow state reached i bound pc
      obtain ⟨rfl,offAlignment,offExtent,_⟩ := SourceN.direct_form i bound present size rt off actual
      have different : off ≠ BitVec.ofNat 64 home := by
        intro same
        have written : writesHome home i = true := by simp only [writesHome,actual,same,show ((6 : Reg) == 6) = true from rfl,BEq.rfl,Bool.true_and]
        have equal := of_decide_eq_true (List.all_eq_true.mp unique i (List.mem_range.mpr bound)) written
        exact produced equal
      have outside := other_private_scope run home alignment extent off offAlignment offExtent different
      intro address bytes stored
      rw [actual] at stored
      have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
        simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
      obtain ⟨rfl,rfl⟩ := pair
      rw [reached.frame run state]
      exact outside
    · intro address bytes stored
      apply scope_mono run.a.frames homes [home] _ _ (stores state i reached bound pc (Bool.eq_false_of_ne_true direct) address bytes stored)
      intro offset mem
      have same : offset = home := by simpa using mem
      exact same ▸ member

end SDscan.Split.Quote
