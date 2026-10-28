import SPromote.ContextControl
import SPromote.Boundary

/-!
[inferred] At the root RET, the checked demand set contains all result and
callee-saved registers. LR-origin zero means the original host return address
on both machines, closing the observable register and public-memory endpoint.
-- @ref LLP 0002.003#118-s4-the-route — preserve real root return, outputs and ABI registers.
-/
namespace SPromote.RootReturn
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem link (facts : Links.Facts) (row : Context.Row) (values : Nat → Addr)
    (frame : Addr) (state : Arm64.State)
    (root : (Context.frame row.context).parent = none)
    (checked : Links.returnCheck facts row (.branchReg 30 true) = true)
    (holds : Links.Holds values frame facts state) : state.x 30 = values 0 := by
  change (Abstract.lookup 30 facts.known == some (((Context.frame row.context).parent.map (fun pair => pair.2+1)).getD 0)) = true at checked
  have known : Abstract.lookup 30 facts.known = some 0 := by
    simpa only [root,Option.map_none,Option.getD_none,beq_iff_eq] using checked
  have pointer := holds 30 0 known
  exact (WordView.register 3238 frame state (30 : Fin 31)).symm.trans pointer

theorem demanded (position : Nat) (row : Context.Row)
    (root : (Context.frame row.context).parent = none)
    (valid : Checked.RowValid position row (.branchReg 30 true)) :
    ∀ register ∈ [0,1,2,6,19,20,21,22,23,24,25,26,27,28], register ∈ row.out := by
  have checked := valid.exit
  simp only [Context.exitCheck,root,Option.isNone_none,↓reduceIte] at checked
  intro register member
  exact List.contains_iff_mem.mp (List.all_eq_true.mp checked register member)

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (position : Nat) (row : Context.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row (.branchReg 30 true))
    (root : (Context.frame row.context).parent = none)
    (returnChecked : Links.returnCheck (Links.atRow context index) row (.branchReg 30 true) = true)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Returned frame code host (Word.exec (.branchReg 30 true) source) (Word.exec (.branchReg 30 true) target) := by
  have sourceLink : source.machine.x 30 = host := by
    simpa only [Links.sourceValue,↓reduceIte] using link (Links.atRow context index) row
      (Links.sourceValue (code+72) host) frame source.machine root returnChecked related.sourceLinks
  have targetLink : target.machine.x 30 = host := by
    simpa only [Links.targetValue,↓reduceIte] using link (Links.atRow context index) row
      (Links.targetValue code host) frame target.machine root returnChecked related.targetLinks
  have out := ContextSound.no_write row _ _ (ContextControl.return_definitions position row valid) valid.placement
    (by simpa only [rowAt,rowContext] using related.live)
  have physical (register : Fin 31) (member : register.val ∈ [0,1,2,6,19,20,21,22,23,24,25,26,27,28]) :
      source.machine.x register = target.machine.x register := by
    have placed := out register.val (demanded position row root valid register.val member)
    simpa only [rowContext,ContextPure.plan_physical context register.val (by have := register.isLt; omega),
      WordView.register] using placed
  refine {
    sourcePC := ?_
    targetPC := ?_
    result := ?_
    hostRegisters := ?_
    stack := related.stack
    vectors := related.vectors
    reserved := related.reserved.1
    memory := related.memory
    initialized := fun address member => by
      change (source.initialized address || FragmentV1Machine.written (.branchReg 30 true) source.machine address) =
        (target.initialized address || FragmentV1Machine.written (.branchReg 30 true) target.machine address)
      rw [show FragmentV1Machine.written (.branchReg 30 true) source.machine address = false from rfl,
        show FragmentV1Machine.written (.branchReg 30 true) target.machine address = false from rfl,
        Bool.or_false,Bool.or_false]
      exact related.initialized address member }
  · change source.machine.readX 30 = host
    simpa only [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.read_reg] using sourceLink
  · change target.machine.readX 30 = host
    simpa only [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.read_reg] using targetLink
  · intro register member
    apply physical register
    have included : [0,1,2] ++ [6,19,20,21,22,23,24,25,26,27,28] =
        ([0,1,2,6,19,20,21,22,23,24,25,26,27,28] : List Nat) := rfl
    rw [←included]
    exact List.mem_append_left _ member
  · intro register lower upper
    by_cases original : register = 30
    · subst register
      exact sourceLink.trans targetLink.symm
    · by_cases reserved : register = 29
      · subst register
        exact related.reserved.2
      · apply physical
        have bound := register.isLt
        have not30 : register.val ≠ 30 := fun same => original (Fin.ext same)
        have not29 : register.val ≠ 29 := fun same => reserved (Fin.ext same)
        simp only [List.mem_cons,List.not_mem_nil,or_false]
        omega

#print axioms execute
end SPromote.RootReturn
