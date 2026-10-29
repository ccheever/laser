import SClean.Split.Values.Source.ReadClass
import SPromote.MainSafety

/-!
[inferred] Promotion retains the stronger reached-read classification. Real
address equality transports ordinary and borrowed accesses; the checked
position map transports the unique pool site.
-- @ref LLP 0002.003#34-producers — preserve source read provenance through the proved promotion image.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem promotion_indirect (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (actual : SPromote.Context.sourceInstruction index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (classified : ReadClass frame code 20056 source.machine.pc ⟨true,source.machine.x rn+offset,size.bytes⟩) :
    ReadPrimitive frame code 19984 (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) target := by
  obtain ⟨position,valid,rowContext,_rowIndex⟩ := SPromote.ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
  rw [actual] at valid
  have placed : SPromote.Placement.Related (SPromote.Context.plan (SPromote.Context.rowAt context index).context)
      (SPromote.Context.rowAt context index).live
      (SPromote.WordView.view 3238 frame source.machine) (SPromote.WordView.view 3238 frame target.machine) := by
    simpa only [rowContext] using related.live
  have needed := (SPromote.ContextMemory.load_effects _ size rt rn offset nonframe ordinary valid.effects).2.1
  have address := SPromote.ContextMemory.physical position _ _ frame source.machine target.machine valid placed rn needed
  have moved := relocate_class frame code index (SPromote.SuccessorBounds.source context index bounds)
    source.machine.pc target.machine.pc related.sourcePC related.targetPC _ classified
  change if (Recipe.reg rn).toNat = 6 then True else _
  rw [Recipe.reg_toNat,if_neg nonframe]
  intro event member
  rw [SPromote.MemoryResources.accesses] at member
  have same := List.mem_singleton.mp member
  subst event
  rw [←address]
  exact moved

theorem promotion_private (frame code : Addr) (target : FragmentV1Machine.State)
    (index newIndex : Nat) (load : Bool) (rt : Arm64.Reg) (offset : Addr) :
    ReadPrimitive frame code 19984
      (SPromote.TargetCheck.relocated index newIndex
        (SPromote.TargetCheck.expected (.memory load .x rt 6 (.offset offset)))) target := by
  by_cases promoted : SPromote.Static.plan (100000+offset.toNat) ≠ 100000+offset.toNat
  all_goals
    cases load <;> simp [SPromote.TargetCheck.expected,promoted,SPromote.TargetCheck.relocated,SPromote.Transform.move,ReadPrimitive]

theorem promotion_main (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (facts : SPromote.Pointers.Facts) (pointers : SPromote.Pointers.Holds frame facts source.machine)
    (borrowed : SPromote.Pointers.borrowedCheck facts (SPromote.Context.sourceInstruction index) = true)
    (notCall : SPromote.Static.isCall (SPromote.Context.sourceInstruction index) = false)
    (publicBytes : PublicScope.Primitive frame code (SPromote.Context.sourceInstruction index) source) :
    ReadPrimitive frame code 19984 (SPromote.Target.instructionAt (SPromote.Target.point index)) target := by
  rw [SPromote.ActualMain.noncall index (SPromote.SuccessorBounds.source context index bounds) notCall]
  have form := SPromote.FormsSound.checked index (SPromote.SuccessorBounds.source context index bounds)
  cases actual : SPromote.Context.sourceInstruction index with
  | memory load size register base address =>
    rw [actual] at form borrowed publicBytes
    cases address with
    | pre offset => contradiction
    | post offset => contradiction
    | reg input extend amount => contradiction
    | offset offset =>
      simp only [SPromote.Forms.check,Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq] at form
      let rt : Fin 31 := ⟨register.toNat,form.1.1.2⟩
      let rn : Fin 31 := ⟨base.toNat,form.1.2⟩
      have equal : Arm64.Instr.memory load size register base (.offset offset) =
          .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) :=
        (congrArg (fun r => Arm64.Instr.memory load size r base (.offset offset))
          (SPromote.PrivateForm.register register form.1.1.2)).trans
          (congrArg (fun r => Arm64.Instr.memory load size (Recipe.reg rt) r (.offset offset))
            (SPromote.PrivateForm.register base form.1.2))
      rw [equal] at borrowed publicBytes ⊢
      by_cases direct : rn.val = 6
      · have baseEq : Recipe.reg rn = (6 : Arm64.Reg) := by
          apply BitVec.eq_of_toNat_eq
          rw [Recipe.reg_toNat,show (6 : Arm64.Reg).toNat = 6 from rfl]
          exact direct
        have actualTyped := actual.trans equal
        rw [baseEq] at actualTyped
        obtain ⟨position,valid,_context,_index⟩ := SPromote.ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
        rw [actualTyped] at valid
        obtain ⟨word,_slot,_value⟩ := SPromote.PrivateForm.offset position _ load size (Recipe.reg rt) offset valid
        subst size
        rw [baseEq]
        exact promotion_private frame code target index (SPromote.Target.point index) load _ offset
      · rw [SPromote.MemoryRewrite.expected load size rt rn offset direct]
        cases load with
        | false => trivial
        | true =>
          have classified := source_read_class frame code facts source size rt rn offset direct pointers borrowed publicBytes
          exact promotion_indirect frame code host context index source target size rt rn offset bounds related
            (actual.trans equal) direct (form.2.resolve_left direct) classified
  | adr page register offset =>
    cases page <;> simp [SPromote.TargetCheck.expected,SPromote.TargetCheck.relocated,ReadPrimitive]
  | _ =>
    solve
    | simp [SPromote.TargetCheck.expected,SPromote.TargetCheck.relocated,ReadPrimitive]
    | rw [actual] at form; contradiction

#print axioms promotion_main
end SClean.Split.Values.Source
