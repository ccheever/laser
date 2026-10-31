import SDscan.Split.Quote.ZeroChecks
import SDscan.Split.Quote.ContextBoundary

/-! [inferred] Every actual source prefix has x21 = 0 at the ordinary
quote entry, conditional on the independently named source flow invariant.
No target execution assumption is used.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the open-quote flag from its canonical initialization and incoming edges.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem source_pc_injective (base : Addr) (i j : Nat) (ib : i < 4359) (jb : j < 4359)
    (same : base+BitVec.ofNat 64 (4*i) = base+BitVec.ofNat 64 (4*j)) : i = j := by
  have bits : BitVec.ofNat 64 (4*i) = BitVec.ofNat 64 (4*j) := by bv_omega
  have value := congrArg BitVec.toNat bits
  simp only [BitVec.toNat_ofNat] at value
  omega

theorem SourceReachable.after (run : Run 2) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (code : List Instr)
    (safe : Word.Safe code state) (located : Word.Located sourceImage code state) :
    SourceReachable run (Word.execute code state) := by
  obtain ⟨head,equal,headSafe,headLocated⟩ := reached
  refine ⟨head++code,?_,?_,?_⟩
  · rw [Word.execute_append,←equal]
  · rw [Word.safe_append,←equal]
    exact ⟨headSafe,safe⟩
  · rw [Word.located_append,←equal]
    exact ⟨headLocated,located⟩

theorem SourceReachable.entry (run : Run 2) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : state.entry = (sourceInitial run).entry := by
  obtain ⟨head,rfl,_safe,_located⟩ := reached
  exact Word.execute_entry head (sourceInitial run)

def ZeroState (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ j,
  zeroRegion j = true → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j) → state.machine.x 21 = 0#64

theorem initial_zero (run : Run 2) : ZeroState run (sourceInitial run) := by
  intro j inside pc
  have region := of_decide_eq_true inside
  have initialPC := (initial_context run).sourcePC
  have eq : 0 = j := source_pc_injective _ 0 j (by decide) (by omega) (initialPC.symm.trans pc)
  omega

theorem zeroing_3668 (state : Arm64.State) : (Arm64.exec (Dead.code 3668) state).x 21 = 0#64 := by
  have actual : Dead.code 3668 = .moveWide .x64 .movz 21 0 0 := by decide +kernel
  rw [actual]
  rfl

theorem zero_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (before : ZeroState run state) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    ZeroState run (Word.exec (Dead.code i) state) := by
  intro j inside afterPC
  have region := of_decide_eq_true inside
  have jb : j < 4359 := by omega
  rcases flow state i reached bound pc with returned | ⟨k,edge,nextPC⟩
  · have outside := source_point_outside run state (reached.entry run state) j (by simpa [sourceImage] using jb)
    have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
    rw [input] at outside
    exact False.elim (outside (afterPC.symm.trans returned))
  · have checked := dead_point_checked i bound
    simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    have kb := (of_decide_eq_true (List.all_eq_true.mp checked.2 k edge)).1
    have same : k = j := source_pc_injective _ k j kb jb (nextPC.symm.trans afterPC)
    subst k
    rcases zero_predecessor i j bound edge inside with initialized | ⟨wasInside,preserved⟩
    · subst i
      exact zeroing_3668 state.machine
    · exact (preserves21_sound _ preserved state.machine).trans (before i wasInside pc)

theorem zero_after (run : Run 2) (flow : SourceFlowInvariant run) (head : List Instr)
    (safe : Word.Safe head (sourceInitial run)) (located : Word.Located sourceImage head (sourceInitial run)) :
    ZeroState run (Word.execute head (sourceInitial run)) := by
  have walk : ∀ (code : List Instr) (state : FragmentV1Machine.State), SourceReachable run state →
      ZeroState run state → Word.Safe code state → Word.Located sourceImage code state →
      ZeroState run (Word.execute code state) := by
    intro code
    induction code with
    | nil => intro state _before zero _safe _located; exact zero
    | cons instruction rest ih =>
      intro state reached zero safe located
      obtain ⟨i,bound,word,pc⟩ := located.1
      have ib : i < 4359 := by simpa [sourceImage] using bound
      have codeAt : instruction = Dead.code i := by
        change ((List.range 4359).map Dead.code)[i]? = some instruction at word
        simpa [List.getElem?_map,List.getElem?_range,ib] using word.symm
      subst instruction
      have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
      rw [input] at pc
      have nextReached := reached.after run state [Dead.code i] ⟨safe.1,trivial⟩ ⟨located.1,trivial⟩
      exact ih _ nextReached (zero_step run flow state reached zero i ib pc) safe.2 located.2
  exact walk head (sourceInitial run) ⟨[],rfl,trivial,trivial⟩ (initial_zero run) safe located

theorem open_quote_of_flow (run : Run 2) (flow : SourceFlowInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669)) : state.machine.x 21 = 0#64 := by
  obtain ⟨head,rfl,safe,located⟩ := reached
  exact zero_after run flow head safe located 3669 (by decide +kernel) pc

#print axioms open_quote_of_flow
end SDscan.Split.Quote
