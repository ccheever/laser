import SShape.Split.Values.MemoryFacts
import SShape.Split.Values.LinkRows
import SShape.Split.Values.Registers

-- @ref LLP 0002.003#34-producers — replay unchanged memory instructions, separating ordinary data from saved code origins.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] demands Certificate.proposal Certificate.source

def Carry (index : Nat) (after : List Nat) : Prop :=
  ∀ q ∈ after, q ∉ (demand index).defs → q ∈ ordinaryLive index

theorem next_carry (index next : Nat) (bound : index < 4419) (member : next ∈ (demand index).next) :
    Carry index (ordinaryLive next) := by
  intro q needed unwritten
  have needed := List.mem_filter.mp needed
  exact List.mem_filter.mpr ⟨(site_facts index bound).carry next member q needed.1 unwritten,needed.2⟩

theorem memory_row (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (after : List Nat) (carried : Carry index after) (noLink : ∀ q ∈ after, q ≠ 30)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode)
    (safe : ∀ event ∈ Lower.accesses (.memory load size rt rn mode) source.machine, AccessAllowed source event)
    (primitive : Monitor.Footprint run.a (.memory load size rt rn mode) source) :
    DataAfter run (Word.exec (.memory load size rt rn mode) source) (Word.exec (.memory load size rt rn mode) target) ∧
    LiveEq after (Word.exec (.memory load size rt rn mode) source).machine (Word.exec (.memory load size rt rn mode) target).machine := by
  have form := (site_facts index bound).form
  rw [actual] at form
  have parts := STune.Split.Values.memory_form load size rt rn mode form
  have pins := memory_pins index bound
  rw [actual] at pins
  have physical : rt.toNat < 31 ∧ rn.toNat < 31 := by
    simp only [memoryPins,Bool.and_eq_true,decide_eq_true_eq] at pins
    exact pins.1.1
  have definitions := fixed_defs index bound
  rw [actual] at definitions
  have defs : (demand index).defs = if load then SPromote.Static.register rt else [] := of_decide_eq_true definitions
  have carryReg (q : Nat) (needed : q ∈ after) (different : q ≠ rt.toNat) : q ∈ ordinaryLive index := by
    apply carried q needed
    rw [defs]
    cases load <;> simp [SPromote.Static.register,physical.1,different]
  have keepReg (store : load = false) (q : Nat) (needed : q ∈ after) : q ∈ ordinaryLive index := by
    apply carried q needed
    rw [defs,store]
    simp
  by_cases link : rt = 30
  · subst rt
    simp only [STune.Split.Values.instructionForm,↓reduceIte] at form
    cases mode with
    | offset offset =>
      obtain ⟨rfl,rfl,member⟩ := of_decide_eq_true form
      refine ⟨saved_link run index source target pair load offset member safe,?_⟩
      cases load with
      | true =>
        exact live_load _ _ source.machine target.machine .x 30 6 (.offset offset) (by decide) ⟨offset,Or.inl rfl⟩
          equal carryReg (fun _ member => False.elim (noLink 30 member rfl))
      | false =>
        exact live_store _ _ source.machine target.machine .x 30 6 (.offset offset) (by decide) ⟨offset,Or.inl rfl⟩
          equal (keepReg rfl)
    | reg r ext amount => contradiction
    | pre offset => contradiction
    | post offset => contradiction
  · have operands := memory_operands run index source target bound equal load size rt rn mode actual
    cases load with
    | true =>
      have read := ordinary_read run index source target pair size rt rn rt rn mode mode link primitive operands.1
      refine ⟨?_,live_load _ _ source.machine target.machine size rt rn mode parts.1 parts.2.1 equal carryReg (fun _ _ => read)⟩
      apply frame_fields run index source target _ _ pair (no_store_frame _ source rfl) (no_store_frame _ target rfl)
      change Links.Tagged run.a.imageBase (run.target.machine.x 30)
        ((Arm64.exec (.memory true size rt rn mode) source.machine).x 30)
        ((Arm64.exec (.memory true size rt rn mode) target.machine).x 30)
      rw [STune.Split.Values.load_link_frame source.machine size rt rn mode parts.1 parts.2.1 link,
        STune.Split.Values.load_link_frame target.machine size rt rn mode parts.1 parts.2.1 link]
      exact pair.link
    | false =>
      have memory := STune.Split.Values.common_store (Monitor.Domain run.a) source target size rt rn rt rn mode mode
        parts.1 parts.2.1 parts.2.1 operands.1 (operands.2 rfl link) pair.memory
      have tag : Links.Tagged run.a.imageBase (run.target.machine.x 30)
          ((Word.exec (.memory false size rt rn mode) source).machine.x 30)
          ((Word.exec (.memory false size rt rn mode) target).machine.x 30) := by
        change Links.Tagged run.a.imageBase (run.target.machine.x 30)
          ((Arm64.exec (.memory false size rt rn mode) source.machine).x 30)
          ((Arm64.exec (.memory false size rt rn mode) target.machine).x 30)
        rw [STune.Split.Values.store_link_frame source.machine size rt rn mode parts.1 parts.2.1,
          STune.Split.Values.store_link_frame target.machine size rt rn mode parts.1 parts.2.1]
        exact pair.link
      have outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links
          (Arm64.address source.machine rn mode).1 size.bytes := by
        exact (show SPromote.Scope.Outside run.a.frames SPromote.Context.links
          (Arm64.address source.machine rn mode).1 size.bytes ∧ _ from by
            simpa only [Monitor.Footprint,STune.Split.Values.SourceReads.Primitive,link,↓reduceIte] using primitive).1
      have words := Links.link_pairs_outside run.a.frames _ source target
        (.memory false size rt rn mode) (.memory false size rt rn mode) pair.words
        (by intro address bytes member; have same := List.mem_singleton.mp member; cases same; exact outside)
        (by intro address bytes member; have same := List.mem_singleton.mp member; cases same; rw [←operands.1]; exact outside)
      exact ⟨⟨memory,tag,words⟩,live_store _ _ source.machine target.machine size rt rn mode parts.1 parts.2.1 equal (keepReg rfl)⟩

end SShape.Split.Values
