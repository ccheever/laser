import SDscan.Split.Line.ProtectedSlots
import SDscan.Split.Line.LinkState

-- @ref LLP 0002.003#34-producers — root argument stores and LR spills preserve each other's protected slots.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def isRootStore : Instr → Bool
  | .memory false .x _ 6 (.offset off) => decide (off = 18944 ∨ off = 19616)
  | _ => false

theorem link_store_root_scope (run : Run 3) (state : FragmentV1Machine.State) (base : state.machine.x 6 = run.a.frames)
    (slot : Fin 3238) (member : 8*slot.val ∈ SPromote.Context.links) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores
      (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state.machine →
      SPromote.Scope.Outside run.a.frames rootSlots address bytes := by
  apply direct_store_scope run.a.frames state.machine 30 slot base run.entry.frameNoWrap rootSlots
    (fun offset member => (root_slot_bounds offset member).1) (fun offset member => (root_slot_bounds offset member).2)
  intro root
  simp only [rootSlots,List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at root
  rcases root with first | second
  · exact root_slots_not_links.1 (first ▸ member)
  · exact root_slots_not_links.2 (second ▸ member)

theorem root_store_link_scope (run : Run 3) (instruction : Instr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (root : isRootStore instruction = true) : LinkOutside run instruction state.machine := by
  unfold isRootStore at root
  split at root
  case h_1 =>
    rename_i rt off
    have choices := of_decide_eq_true root
    rcases choices with rfl | rfl
    · exact direct_store_scope run.a.frames state.machine rt ⟨2368,by decide⟩ base run.entry.frameNoWrap SPromote.Context.links
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) root_slots_not_links.1
    · exact direct_store_scope run.a.frames state.machine rt ⟨2452,by decide⟩ base run.entry.frameNoWrap SPromote.Context.links
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
        (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) root_slots_not_links.2
  case h_2 => contradiction

theorem root_store_home_frame (run : Run 3) (instruction : Instr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (root : isRootStore instruction = true) : HomeFrame run.a instruction state.machine := by
  unfold isRootStore at root
  split at root
  case h_1 =>
    rename_i rt off
    have choices := of_decide_eq_true root
    rcases choices with rfl | rfl
    · intro slot lo hi unassigned
      have cases : slot = 31 ∨ slot = 32 := by omega
      rcases cases with rfl | rfl
      · exact False.elim (unassigned (rootRegisterRef rt) (by simp +decide [rootAction]))
      · have outside := direct_store_scope run.a.frames state.machine rt ⟨2368,by decide⟩ base run.entry.frameNoWrap [19616]
          (by intro offset member; cases List.mem_singleton.mp member; decide)
          (by intro offset member; cases List.mem_singleton.mp member; decide) (by decide)
        exact protected_word run.a.frames [19616] _ state outside 19616 (by simp)
    · intro slot lo hi unassigned
      have cases : slot = 31 ∨ slot = 32 := by omega
      rcases cases with rfl | rfl
      · have outside := direct_store_scope run.a.frames state.machine rt ⟨2452,by decide⟩ base run.entry.frameNoWrap [18944]
          (by intro offset member; cases List.mem_singleton.mp member; decide)
          (by intro offset member; cases List.mem_singleton.mp member; decide) (by decide)
        exact protected_word run.a.frames [18944] _ state outside 18944 (by simp)
      · exact False.elim (unassigned (rootRegisterRef rt) (by simp +decide [rootAction]))
  case h_2 => contradiction

#print axioms root_store_link_scope
#print axioms root_store_home_frame
end SDscan.Split.Line
