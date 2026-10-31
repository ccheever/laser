import SDscan.Split.Line.Pure

/-! [inferred] Extract the checked live-demand conditions. The actual
successor must belong to the proposed interprocedural CFG; saved-return
provenance is needed to discharge that hypothesis on RET.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep dynamic control provenance distinct from finite liveness checks.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem demand_inputs (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (key : Nat) (used : key ∈ (effects instruction).1) :
    key ∈ live index := by
  have checked := demand_checked index bound
  simp only [demandCheck,actual,Bool.and_eq_true] at checked
  exact List.contains_iff_mem.mp (List.all_eq_true.mp checked.2.1.1 key used)

theorem demand_carried (index next : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction)
    (edge : next ∈ successors demandData.calls index instruction)
    (key : Nat) (member : key ∈ live next) (unwritten : key ∉ (effects instruction).2) :
    key ∈ live index := by
  have checked := demand_checked index bound
  simp only [demandCheck,actual,Bool.and_eq_true] at checked
  have successor := List.all_eq_true.mp checked.2.1.2 next edge
  have carry := (Bool.and_eq_true_iff.mp successor).2
  have filtered : key ∈ (live next).filter (fun key => key ∉ (effects instruction).2) :=
    List.mem_filter.mpr ⟨member,by simpa only [decide_eq_true_eq] using unwritten⟩
  exact List.contains_iff_mem.mp (List.all_eq_true.mp carry key filtered)

theorem destination_bound (d : Reg) (flags : Bool) (key : Nat)
    (member : key ∈ SPromote.Static.destination d flags) : key < 64 := by
  simp only [SPromote.Static.destination,List.mem_append] at member
  rcases member with gp | flag
  · unfold SPromote.Static.register at gp
    split at gp
    · rename_i valid
      have equal := List.mem_singleton.mp gp
      omega
    · cases gp
  · cases flags <;> simp_all

theorem normalized_destination_bound (uses : List Nat) (d : Reg) (flags : Bool)
    (summary : SPromote.Static.Effects)
    (checked : some (SPromote.Static.normalize ⟨uses,SPromote.Static.destination d flags⟩) = some summary)
    (key : Nat) (member : key ∈ summary.definitions) : key < 64 := by
  have equal := Option.some.inj checked
  rw [←equal] at member
  exact destination_bound d flags key (by simpa only [SPromote.SummarySound.mem_normalize_definitions] using member)

theorem pure_definition_bound (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects instruction = some summary)
    (key : Nat) (member : key ∈ summary.definitions) : key < 64 := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> try contradiction
  all_goals exact normalized_destination_bound _ _ _ summary checked key member

theorem pure_checked_agree (index next : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (eligible : SPromote.PureSound.supported instruction = true)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects instruction = some summary)
    (edge : next ∈ successors demandData.calls index instruction)
    (source target : Arm64.State) (same : Agree (live index) source target) (stack : source.sp = target.sp) :
    Agree (live next) (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  have equal := pure_effects instruction eligible summary checked
  apply pure_agree instruction eligible summary checked (live index) (live next) source target same stack
  · intro key member
    apply demand_inputs index bound instruction actual key
    rw [equal]; exact member
  · intro key member unwritten
    apply demand_carried index next bound instruction actual edge key member
    rw [equal]; exact unwritten
  · intro r member
    apply demand_carried index next bound instruction actual edge (64+r.val) member
    rw [equal]
    intro written
    have small := pure_definition_bound instruction eligible summary checked (64+r.val) written
    omega

#print axioms pure_checked_agree
end SDscan.Split.Line
