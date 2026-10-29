import SPromote.MainSafety

/-!
[inferred] Promotion preserves the stronger access classification on each
ordinary main word, not merely data safety. This is an additive adapter over
the unchanged promotion proof. PromotionWitness composes these rules with
call/resume chunks and the strengthened original trace.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the source footprint needed when a later cleanup relocates the canonical pool.
-/
namespace SClean.PromotionScopeMain
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem indirect (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (load : Bool) (size : Arm64.Size)
    (rt rn : Fin 31) (offset : Addr)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (actual : SPromote.Context.sourceInstruction index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (primitive : SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source) :
    SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) target := by
  obtain ⟨position,valid,rowContext,_rowIndex⟩ := SPromote.ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
  rw [actual] at valid
  have placed : SPromote.Placement.Related (SPromote.Context.plan (SPromote.Context.rowAt context index).context)
      (SPromote.Context.rowAt context index).live
      (SPromote.WordView.view 3238 frame source.machine) (SPromote.WordView.view 3238 frame target.machine) := by
    simpa only [rowContext] using related.live
  have needed : rn.val ∈ (SPromote.Context.rowAt context index).uses := by
    cases load with
    | false => exact (SPromote.ContextMemory.store_effects _ size rt rn offset nonframe ordinary valid.effects).2.1
    | true => exact (SPromote.ContextMemory.load_effects _ size rt rn offset nonframe ordinary valid.effects).2.1
  have address := SPromote.ContextMemory.physical position _ _ frame source.machine target.machine valid placed rn needed
  have classified := SPromote.PrimitiveMemory.classified frame code SPromote.Context.proposal.taken source load size rt rn offset nonframe primitive
  rw [SPromote.PrimitiveMemory.definition frame code SPromote.Context.proposal.taken target load size rt rn offset nonframe]
  intro event member
  rw [SPromote.MemoryResources.accesses] at member
  have eventEq := List.mem_singleton.mp member
  subst event
  rw [←address]
  exact classified

theorem private_expected (frame code : Addr) (taken : List Nat) (target : FragmentV1Machine.State)
    (index newIndex : Nat) (load : Bool) (rt : Arm64.Reg) (offset : Addr) :
    SPromote.AccessClass.Primitive frame code taken
      (SPromote.TargetCheck.relocated index newIndex
        (SPromote.TargetCheck.expected (.memory load .x rt 6 (.offset offset)))) target := by
  by_cases promoted : SPromote.Static.plan (100000+offset.toNat) ≠ 100000+offset.toNat
  all_goals
    cases load <;> simp [SPromote.TargetCheck.expected,promoted,SPromote.TargetCheck.relocated,
      SPromote.AccessClass.Primitive,SPromote.Transform.move,Lower.accesses]

theorem main (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (notCall : SPromote.Static.isCall (SPromote.Context.sourceInstruction index) = false)
    (primitive : SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken
      (SPromote.Context.sourceInstruction index) source) :
    SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken
      (SPromote.Target.instructionAt (SPromote.Target.point index)) target := by
  rw [SPromote.ActualMain.noncall index (SPromote.SuccessorBounds.source context index bounds) notCall]
  have form := SPromote.FormsSound.checked index (SPromote.SuccessorBounds.source context index bounds)
  cases actual : SPromote.Context.sourceInstruction index with
  | memory load size register base address =>
    rw [actual] at form primitive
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
      rw [equal] at primitive ⊢
      by_cases direct : rn.val = 6
      · have baseEq : Recipe.reg rn = (6 : Arm64.Reg) := by
          apply BitVec.eq_of_toNat_eq
          rw [Recipe.reg_toNat,show (6 : Arm64.Reg).toNat = (6 : Nat) from rfl]
          exact direct
        have actualTyped := actual.trans equal
        rw [baseEq] at actualTyped
        obtain ⟨position,valid,_context,_index⟩ := SPromote.ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
        rw [actualTyped] at valid
        obtain ⟨word,_slot,_value⟩ := SPromote.PrivateForm.offset position _ load size (Recipe.reg rt) offset valid
        subst size
        rw [baseEq]
        exact private_expected frame code SPromote.Context.proposal.taken target index (SPromote.Target.point index) load _ offset
      · rw [SPromote.MemoryRewrite.expected load size rt rn offset direct]
        exact indirect frame code host context index source target load size rt rn offset bounds related
          (actual.trans equal) direct (form.2.resolve_left direct) primitive
  | adr page register offset =>
    cases page <;> simp [SPromote.TargetCheck.expected,SPromote.TargetCheck.relocated,SPromote.AccessClass.Primitive,Lower.accesses]
  | _ =>
    solve
    | simp [SPromote.TargetCheck.expected,SPromote.TargetCheck.relocated,SPromote.AccessClass.Primitive,Lower.accesses]
    | rw [actual] at form; contradiction

#print axioms main
#print axioms indirect
#print axioms private_expected
end SClean.PromotionScopeMain
