import SClean.Split.Safety.TwinOffset
import SClean.Split.Safety.TwinPoolLoad
import SClean.Split.Safety.TwinKind

/-!
[inferred] One actual source step preserves the local relocation invariant
at any actual in-image successor. Both safety premises concern source images.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose local source rules without assuming cleaned-path safety.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem twin_ordinary_not_pool (run : Run) (index next : Nat) (source : FragmentV1Machine.State)
    (bound : index < 8985) (ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996))
    (sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec (Position.source index) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next))
    (origins : SourceReturn (BitVec.ofNat 64 run.base) (run.target.machine.x 30) (source.machine.x 30)) :
    next ≠ 4995 ∧ next ≠ 4996 := by
  constructor <;> intro same <;> subst next
  · have predecessor := guard_actual_predecessor run source index 4995 bound (by decide) (by decide) sourcePC nextPC origins
    omega
  · have predecessor := guard_actual_predecessor run source index 4996 bound (by decide) (by decide) sourcePC nextPC origins
    omega

theorem twin_source_step (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985) (nextBound : next < 8985)
    (sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec (Position.source index) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next))
    (origins : SourceReturn (BitVec.ofNat 64 run.base) (run.target.machine.x 30) (source.machine.x 30))
    (history : GuardHistory index source.machine)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (Position.source index) other.machine, AccessAllowed other event)
    (sourceScope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (Position.source index) source)
    (otherScope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 (shadowBase run)) SPromote.Context.proposal.taken
      (Position.source index) other) :
    TwinRelated run next (Word.exec (Position.source index) source) (Word.exec (Position.source index) other) ∧
      (Word.exec (Position.source index) other).machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) := by
  have sequential (checked : Recipe.sequential (Position.source index) = true) : next = index+1 := by
    apply source_sequential_index _ source.machine index next bound nextBound sourcePC
    change (Arm64.exec (Position.source index) source.machine).pc = _ at nextPC
    rw [Recipe.sequential_pc _ _ checked] at nextPC
    exact nextPC
  by_cases atAdr : index = 4994
  · subst index
    have same := sequential (by decide +kernel)
    subst next
    exact ⟨twin_adr run source other related sourcePC otherPC,
      twin_sequential_pc run source other _ 4994 4995 sourcePC otherPC nextPC (by decide +kernel)⟩
  by_cases atAdd : index = 4995
  · subst index
    have same := sequential (by decide +kernel)
    subst next
    exact ⟨twin_pool_add run source other related (guarded_pool_index source.machine history),
      twin_sequential_pc run source other _ 4995 4996 sourcePC otherPC nextPC (by decide +kernel)⟩
  by_cases atLoad : index = 4996
  · subst index
    have same := sequential (by decide +kernel)
    subst next
    exact ⟨twin_pool_load run source other related (guard_history_bound source.machine history) sourceSafe otherSafe,
      twin_sequential_pc run source other _ 4996 4997 sourcePC otherPC nextPC (by decide +kernel)⟩
  have ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996) := by omega
  have notPool := twin_ordinary_not_pool run index next source bound ordinary sourcePC nextPC origins
  have form := twin_instruction_form index bound _ rfl ordinary
  have kind := twin_kind index (Position.source index) form
  cases kind with
  | call offset actual =>
    have notTemporary := link_control_not_temporary index _ actual rfl
    have callPC : source.machine.pc+offset = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next) := by
      simpa only [actual,Word.exec,Arm64.exec] using nextPC
    rw [actual]
    exact ⟨twin_call_step run index next source other offset related sourcePC otherPC
        (twin_full_carry index next notTemporary atLoad) notPool,
      twin_relative_pc run source.machine other.machine index next offset sourcePC otherPC callPC⟩
  | control eligible =>
    have control := twin_control_pc run index next source other related bound nextBound _ rfl form eligible atLoad sourcePC otherPC nextPC
    have carry : ∀ register : Fin 31, register.val ∈ twinLive next → register.val ∈ twinLive index := by
      rcases control.2 with edge | returned
      · exact control_carry index next bound _ rfl eligible edge
      · exact twin_full_carry index next (link_control_not_temporary index _ returned rfl) atLoad
    exact ⟨twin_noncall_step run index next source other _ eligible related carry notPool,control.1⟩
  | memory load size rt rn offset actual =>
    have linear : Recipe.sequential (Position.source index) = true := by rw [actual]; rfl
    refine ⟨?_,twin_sequential_pc run source other _ index next sourcePC otherPC nextPC linear⟩
    rw [actual] at sourceSafe otherSafe sourceScope otherScope ⊢
    exact twin_offset_step run index next source other related bound load size rt rn offset actual ordinary
      sourceSafe otherSafe sourceScope otherScope notPool
  | pure eligible effects found =>
    have linear : Recipe.sequential (Position.source index) = true := by
      generalize actual : Position.source index = instruction at eligible ⊢
      cases instruction <;> first | rfl | contradiction
    have same := sequential linear
    have edge : next ∈ twinSuccessors index (Position.source index) := by
      rw [same]
      generalize actual : Position.source index = instruction at eligible ⊢
      cases instruction <;> first | exact List.mem_cons_self | contradiction
    exact ⟨twin_pure_step run index next source other related bound _ rfl effects found eligible ordinary edge notPool sourceSafe otherSafe,
      twin_sequential_pc run source other _ index next sourcePC otherPC nextPC linear⟩

end SClean.Split.Safety
