import STune.Split.Memory.Identity
import STune.Split.Memory.SourceAccess
import SClean.PositionSound

/-!
[inferred] Recover an actual cleanup cursor for every front of the clean
trace. Ordinary read provenance and the pool bound are facts about this
source execution, independent of any tuned row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the proved source footprint to the actual clean prefix.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure SourceFront (run : STune.Run) (head : List Instr) (instruction : Instr) where
  old : SClean.Split.Run
  input : old.a = run.a
  entry : old.target = Reference.state run.a run.target
  before : List Instr
  after : List Instr
  cursor : Cursor old (SClean.Split.Memory.Replay.stateAt old before)
    (Word.execute head old.target)
  split : old.instructions = before++cursor.instruction::after
  kept : SClean.Position.kept cursor.index = true
  projected : cursor.next = some instruction

theorem source_front (run : STune.Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : run.instructions = head++instruction::tail) : Nonempty (SourceFront run head instruction) := by
  obtain ⟨old,input,entry,trace⟩ := precedent run
  have oldSplit : old.cleaned = head++instruction::tail := trace.trans split
  obtain ⟨before,current,after,all,projected,kept,target,⟨cursor⟩⟩ :=
    Precedent.cursor_at_clean_prefix old head instruction tail oldSplit
  have actual := cursor.source_instruction before current after all
  have coordinate := SClean.Split.Memory.Replay.prefix_index old before cursor.index cursor.indexBound cursor.machine.sourcePC
  rw [coordinate] at kept target
  have selected : cursor.next = some instruction := by
    rw [cursor.targetShape,kept]
    simpa only [↓reduceIte,target]
  rw [actual] at all
  exact ⟨⟨old,input,entry,before,after,cursor,all,kept,selected⟩⟩

namespace SourceFront
variable {run : STune.Run} {head : List Instr} {instruction : Instr}

theorem coordinate (front : SourceFront run head instruction) :
    STune.sourceIndex (Word.execute head (Reference.state run.a run.target)) =
      SClean.Position.point front.cursor.index := by
  have pc := front.cursor.machine.targetPC
  have pc' : (Word.execute head (Reference.state run.a run.target)).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point front.cursor.index) :=
    ((congrArg (fun state => (Word.execute head state).machine.pc) front.entry).symm.trans pc).trans
      (congrArg (fun a : EntryInput => a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point front.cursor.index)) front.input)
  have entry : (Word.execute head (Reference.state run.a run.target)).entry.input = run.a := by
    rw [Word.execute_entry]; rfl
  apply STune.sourceIndex_of_pc _ _ (position_target_bound _ front.cursor.indexBound front.kept)
  rw [entry]
  exact pc'

theorem memory_source (front : SourceFront run head instruction)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : instruction = .memory load size rt rn mode) :
    front.cursor.instruction = .memory load size rt rn mode := by
  have selected := front.cursor.targetShape
  rw [front.kept] at selected
  have literal : SClean.Position.target (SClean.Position.point front.cursor.index) = .memory load size rt rn mode := by
    simpa only [↓reduceIte,Option.some.injEq] using selected.symm.trans (front.projected.trans (congrArg some shape))
  rw [←front.cursor.sourceShape]
  exact precedent_memory_identity _ front.cursor.indexBound front.kept load size rt rn mode literal

theorem provenance (front : SourceFront run head instruction)
    (load : Bool) (size : Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (shape : instruction = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (notPool : STune.sourceIndex (Word.execute head (Reference.state run.a run.target)) ≠ SClean.Position.point 4996) :
    SClean.Split.Safety.FixedRange run.a
      ⟨load,(Word.execute head (Reference.state run.a run.target)).machine.x rn+offset,size.bytes⟩ ∧
    SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 front.old.base) SPromote.Context.proposal.taken
      ⟨load,(Word.execute head (Reference.state run.a run.target)).machine.x rn+offset,size.bytes⟩ := by
  have noPool : front.cursor.index ≠ 4996 := by
    intro equal
    apply notPool
    rw [front.coordinate,equal]
  have facts := Precedent.common_provenance front.old front.before front.after _ front.cursor front.split
    load size rt rn offset nonframe ordinary scalar (front.memory_source load size _ _ _ shape)
    (by rw [front.projected,shape]) noPool
  rw [front.input,front.entry] at facts
  exact facts

theorem kept_injective (i j : Nat) (leftBound : i < 8985) (rightBound : j < 8985)
    (leftKept : SClean.Position.kept i = true) (rightKept : SClean.Position.kept j = true)
    (same : SClean.Position.point i = SClean.Position.point j) : i = j := by
  have strict (a b : Nat) (bound : a < 8985) (upper : b < 8985) (ordered : a < b)
      (kept : SClean.Position.kept a = true) : SClean.Position.point a < SClean.Position.point b := by
    have growth := SClean.PositionSound.step a bound
    have monotone := SClean.PositionSound.monotone (a+1) b (by omega) (by omega)
    rw [kept] at growth
    simp only [↓reduceIte] at growth
    omega
  by_cases equal : i = j
  · exact equal
  · rcases Nat.lt_or_gt_of_ne equal with before | after
    · have := strict i j leftBound rightBound before leftKept
      omega
    · have := strict j i rightBound leftBound after rightKept
      omega

theorem pool_range (front : SourceFront run head instruction)
    (shape : instruction = .memory true .b 0 0 (.offset 0))
    (atPool : STune.sourceIndex (Word.execute head (Reference.state run.a run.target)) = SClean.Position.point 4996) :
    (run.a.imageBase+24108).toNat ≤ ((Word.execute head (Reference.state run.a run.target)).machine.x 0).toNat ∧
    ((Word.execute head (Reference.state run.a run.target)).machine.x 0).toNat < (run.a.imageBase+24108).toNat+309 := by
  have index : front.cursor.index = 4996 := kept_injective front.cursor.index 4996 front.cursor.indexBound (by decide)
    front.kept (by decide +kernel) (front.coordinate.symm.trans atPool)
  have facts := Precedent.pool_provenance front.old front.before front.after _ front.cursor front.split
    (front.memory_source true .b 0 0 (.offset 0) shape) (by rw [front.projected,shape]) index
  rw [front.input,front.entry] at facts
  exact facts

end SourceFront
#print axioms source_front
#print axioms SourceFront.provenance
end STune.Split.Memory
