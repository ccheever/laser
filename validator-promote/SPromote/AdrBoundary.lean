import SPromote.Advance
import SPromote.Control
import SPromote.PrivateOrigins

/-!
[inferred] Canonical-pool ADRs produce equal data pointers because the source
image base is shifted by the eighteen added words.
-- @ref LLP 0002.003#118-s4-the-route — preserve the canonical pool pointer through actual relocation.
-/
namespace SPromote.AdrBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem view (frame : Addr) (state : Arm64.State) (destination : Fin 31) (offset : Addr) :
    WordView.view 3238 frame (Arm64.exec (.adr false (Recipe.reg destination) offset) state) =
      Placement.write (WordView.view 3238 frame state) destination.val (state.pc+offset) := by
  change WordView.view 3238 frame {state.writeX (Recipe.reg destination) (state.pc+offset) with pc := state.pc+4} = _
  rw [WordView.pc,WordView.write_register]

theorem definitions (position : Nat) (row : Context.Row) (destination : Fin 31) (offset : Addr)
    (ordinary : destination.val ≠ 30) (valid : Checked.RowValid position row (.adr false (Recipe.reg destination) offset)) :
    row.definitions = [destination.val] := by
  have effects := valid.effects
  change some (Static.Effects.mk _ ((Static.normalize ⟨[],Static.destination (Recipe.reg destination)⟩).definitions.filter (· != 30))) =
    some (Static.Effects.mk row.uses row.definitions) at effects
  have outputs := congrArg Static.Effects.definitions (Option.some.inj effects)
  dsimp only at outputs
  simpa [Static.normalize,Static.destination,Static.register,destination.isLt,ordinary,Static.ordered,Static.insert] using outputs.symm

theorem machine_frame (state : Arm64.State) (destination : Fin 31) (offset : Addr) :
    (Arm64.exec (.adr false (Recipe.reg destination) offset) state).sp = state.sp ∧
    (Arm64.exec (.adr false (Recipe.reg destination) offset) state).v = state.v := by
  change (state.writeX (Recipe.reg destination) (state.pc+offset)).sp = _ ∧
    (state.writeX (Recipe.reg destination) (state.pc+offset)).v = _
  simp [Arm64.State.writeX,destination.isLt]

theorem register_frame (state : Arm64.State) (destination register : Fin 31) (offset : Addr) (different : register ≠ destination) :
    (Arm64.exec (.adr false (Recipe.reg destination) offset) state).x register = state.x register := by
  exact Recipe.write_reg_other state destination register (state.pc+offset) different

theorem origin (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (row : Context.Row)
    (state : Arm64.State) (destination : Fin 31) (offset : Addr) (ordinary : destination.val ≠ 30)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (holds : Links.Holds values frame facts state) :
    ∀ location tag, Links.after facts row (.adr false (Recipe.reg destination) offset) location = some tag →
      Links.view frame (Arm64.exec (.adr false (Recipe.reg destination) offset) state) location = values tag := by
  change ∀ location tag, Abstract.lookup location facts.known = some tag →
    WordView.view 3238 frame _ location = _
  rw [view]
  exact OriginMachine.write_preserves values (fun q => Abstract.lookup q facts.known) _ destination.val _
    (OriginMachine.unprotected_absent facts names _ (PrivateOrigins.physical_unprotected destination ordinary)) holds

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (destination : Fin 31) (offset : Addr)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context) (rowIndex : row.index = index)
    (valid : Checked.RowValid position row (.adr false (Recipe.reg destination) offset))
    (ordinary : destination.val ≠ 30) (noBase : destination ≠ 6) (no18 : destination ≠ 18) (no29 : destination ≠ 29)
    (rawShape : Static.effects (.adr false (Recipe.reg destination) offset) = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw (.adr false (Recipe.reg destination) offset) (index+1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row (.adr false (Recipe.reg destination) offset) = true)
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (next : (context,index+1) ∈ row.successors) (point : Target.point (index+1) = Target.point index+1)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (.adr false (Recipe.reg destination) offset) source)
      (Word.exec (.adr false (Recipe.reg destination) (TargetCheck.relocatedOffset index (Target.point index) offset)) target) := by
  let targetOffset := TargetCheck.relocatedOffset index (Target.point index) offset
  have pool := valid.pool
  change (decide (4*8967 ≤ (BitVec.ofNat 64 (4*row.index)+offset).toNat) && _) = true at pool
  simp only [Bool.and_eq_true,decide_eq_true_eq] at pool
  have lower := pool.1
  rw [rowIndex] at lower
  have equal := Control.adr_pool source.machine target.machine (code+72) code index (Target.point index) destination offset
    rfl related.sourcePC related.targetPC lower
  have values : source.machine.pc+offset = target.machine.pc+targetOffset := by
    change (source.machine.writeX (Recipe.reg destination) (source.machine.pc+offset)).x destination =
      (target.machine.writeX (Recipe.reg destination) (target.machine.pc+targetOffset)).x destination at equal
    simpa only [Recipe.write_reg_same] using equal
  have placed := ContextSound.single_write row (WordView.view 3238 frame source.machine) (WordView.view 3238 frame target.machine)
    destination.val (source.machine.pc+offset) (target.machine.pc+targetOffset)
    (definitions position row destination offset ordinary valid) valid.placement
    (by simpa only [rowAt,rowContext] using related.live) (fun _ => values)
  have placed : Placement.Related (Context.plan context) row.out
      (WordView.view 3238 frame (Arm64.exec (.adr false (Recipe.reg destination) offset) source.machine))
      (WordView.view 3238 frame (Arm64.exec (.adr false (Recipe.reg destination) targetOffset) target.machine)) := by
    rw [view,view]
    simpa only [rowContext,ContextPure.plan_physical context destination.val (by have := destination.isLt; omega)] using placed
  have left := machine_frame source.machine destination offset
  have right := machine_frame target.machine destination targetOffset
  apply Advance.execute frame code host context index (index+1) source target (.adr false (Recipe.reg destination) offset)
    [.adr false (Recipe.reg destination) targetOffset] position row raw valid rowContext related rawShape (by trivial)
    constantEdge linkEdge next
  · change source.machine.pc+4 = _
    rw [related.sourcePC]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · change target.machine.pc+4 = _
    rw [related.targetPC,point]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · exact placed
  · exact (register_frame source.machine destination 6 offset (Ne.symm noBase)).trans related.sourceBase
  · exact (register_frame target.machine destination 6 targetOffset (Ne.symm noBase)).trans related.targetBase
  · exact left.1.trans (related.stack.trans right.1.symm)
  · exact left.2.trans (related.vectors.trans right.2.symm)
  · exact ⟨(register_frame source.machine destination 18 offset (Ne.symm no18)).trans
      (related.reserved.1.trans (register_frame target.machine destination 18 targetOffset (Ne.symm no18)).symm),
      (register_frame source.machine destination 29 offset (Ne.symm no29)).trans
      (related.reserved.2.trans (register_frame target.machine destination 29 targetOffset (Ne.symm no29)).symm)⟩
  · exact MemoryFrame.pair_frame (Boundary.DataByte frame code) source target _ _
      (fun address member => ⟨related.memory address member,related.initialized address member⟩)
      (MemoryFrame.no_stores _ _ source rfl) (MemoryFrame.no_stores _ _ target rfl)
  · exact Initialization.common_writes _ source target _ _ rfl
      (Initialization.retained_of_slots frame source target related.retainedInit)
  · exact origin _ frame _ row source.machine destination offset ordinary names related.sourceLinks
  · exact origin _ frame _ row target.machine destination targetOffset ordinary names related.targetLinks

#print axioms execute
end SPromote.AdrBoundary
