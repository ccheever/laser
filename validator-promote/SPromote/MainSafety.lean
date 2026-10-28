import SPromote.ActualMain
import SPromote.FrameMain
import SPromote.PrivateForm
import SPromote.MemoryAccess
import SPromote.MemoryRewrite
import SPromote.PrimitiveMemory

/-!
[inferred] Each non-call main word is safe from the source instruction's
permission, checked rewrite, frame runtime and explicit source footprint.
-- @ref LLP 0002.003#118-s4-the-route — discharge actual target main-word data safety for every accepted source form.
-/
namespace SPromote.MainSafety
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem memory (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (bounds : SuccessorBounds.Valid context index) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target) (regions : SafetyTransfer.Regions source target)
    (actual : Context.sourceInstruction index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (ordinary : rn.val ≠ 6 → rt.val ≠ 30)
    (primitive : AccessClass.Primitive frame code Context.proposal.taken (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (TargetCheck.relocated index (Target.point index)
      (TargetCheck.expected (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))) target.machine,
      FragmentV1Machine.AccessAllowed target event := by
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
  rw [actual] at valid
  by_cases direct : rn.val = 6
  · have baseEq : Recipe.reg rn = (6 : Arm64.Reg) := by
      apply BitVec.eq_of_toNat_eq
      rw [Recipe.reg_toNat,show (6 : Arm64.Reg).toNat = (6 : Nat) from rfl]
      exact direct
    rw [baseEq] at valid sourceSafe ⊢
    obtain ⟨word,slot,value⟩ := PrivateForm.offset position _ load size (Recipe.reg rt) offset valid
    subst size
    subst offset
    exact FrameMain.safe frame code host context index source target load rt slot related runtime sourceSafe
  · have notLink := ordinary direct
    have placed : Placement.Related (Context.plan (Context.rowAt context index).context) (Context.rowAt context index).live
        (WordView.view 3238 frame source.machine) (WordView.view 3238 frame target.machine) := by simpa only [rowContext] using related.live
    have needed : rn.val ∈ (Context.rowAt context index).uses := by
      cases load with
      | false => exact (ContextMemory.store_effects _ size rt rn offset direct notLink valid.effects).2.1
      | true => exact (ContextMemory.load_effects _ size rt rn offset direct notLink valid.effects).2.1
    have address := ContextMemory.physical position _ _ frame source.machine target.machine valid placed rn needed
    have classified := PrimitiveMemory.classified frame code Context.proposal.taken source load size rt rn offset direct primitive
    rw [MemoryRewrite.expected load size rt rn offset direct]
    exact MemoryAccess.safe frame code host context index source target load size rt rn offset related regions address sourceSafe classified

theorem safe (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target) (regions : SafetyTransfer.Regions source target)
    (notCall : Static.isCall (Context.sourceInstruction index) = false)
    (primitive : AccessClass.Primitive frame code Context.proposal.taken (Context.sourceInstruction index) source)
    (sourceSafe : ∀ event ∈ Lower.accesses (Context.sourceInstruction index) source.machine, FragmentV1Machine.AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (Target.instructionAt (Target.point index)) target.machine, FragmentV1Machine.AccessAllowed target event := by
  rw [ActualMain.noncall index (SuccessorBounds.source context index bounds) notCall]
  have form := FormsSound.checked index (SuccessorBounds.source context index bounds)
  cases actual : Context.sourceInstruction index with
  | memory load size register base address =>
    rw [actual] at form primitive sourceSafe
    cases address with
    | pre offset => contradiction
    | post offset => contradiction
    | reg input extend amount => contradiction
    | offset offset =>
      simp only [Forms.check,Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq] at form
      let rt : Fin 31 := ⟨register.toNat,form.1.1.2⟩
      let rn : Fin 31 := ⟨base.toNat,form.1.2⟩
      have equal : Arm64.Instr.memory load size register base (.offset offset) =
          .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) :=
        (congrArg (fun r => Arm64.Instr.memory load size r base (.offset offset))
          (PrivateForm.register register form.1.1.2)).trans
          (congrArg (fun r => Arm64.Instr.memory load size (Recipe.reg rt) r (.offset offset))
            (PrivateForm.register base form.1.2))
      rw [equal] at primitive sourceSafe ⊢
      exact memory frame code host context index source target load size rt rn offset bounds related runtime regions
        (actual.trans equal) (fun nonframe => form.2.resolve_left nonframe) primitive sourceSafe
  | adr page register offset =>
    cases page <;> intro event member <;> contradiction
  | _ =>
    intro event member
    first
    | contradiction
    | rw [actual] at form; contradiction

#print axioms safe
end SPromote.MainSafety
