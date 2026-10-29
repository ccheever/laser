import SClean.Split.Safety.TwinLiveSound
import SClean.Split.Safety.TwinLinks
import SClean.Split.Safety.TwinPool
import SClean.ReservedRows
import SPromote.ScalarFrame

/-!
[inferred] Ordinary scalar source instructions preserve the twin relation
under the checked input and carry masks. Pool-creation rows remain separate.
-- @ref LLP 0002.003#34-producers — compose checked source masks with actual scalar execution.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pure_origin_form (instruction : Arm64.Instr)
    (eligible : SPromote.PureSound.supported instruction = true)
    (form : sourceOriginForm instruction = true) :
    RegisterPath.keeps 6 instruction = true ∧ RegisterPath.keeps 30 instruction = true ∧
      SafetyShape.writes instruction = false := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible
  all_goals first
    | contradiction
    | simpa only [sourceOriginForm,Bool.and_eq_true,Bool.not_eq_true'] using form

theorem twin_pure_results (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (instruction : Arm64.Instr) (actual : Position.source index = instruction)
    (effects : SPromote.Static.Effects) (found : SPromote.Static.effects instruction = some effects)
    (eligible : SPromote.PureSound.supported instruction = true)
    (ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996))
    (edge : next ∈ twinSuccessors index instruction) :
    (∀ register : Fin 31, register.val ∈ twinLive next →
      (Arm64.exec instruction source.machine).x register = (Arm64.exec instruction other.machine).x register) ∧
    (Arm64.exec instruction source.machine).flags = (Arm64.exec instruction other.machine).flags := by
  have form := twin_instruction_form index bound instruction actual ordinary
  have inputs := twin_pure_inputs run index source other related instruction effects eligible form found (by omega)
  have noWriteback : SPromote.SummarySound.NoWriteback instruction := by
    cases instruction <;> simp_all [SPromote.PureSound.supported,SPromote.SummarySound.NoWriteback]
  constructor
  · intro register live
    by_cases written : register.val ∈ effects.definitions
    · exact SPromote.PureSound.output_congr instruction effects found eligible source.machine other.machine inputs related.stack register written
    · have carried := (twin_carry index bound instruction actual effects found next edge register.val live).resolve_left written
      rw [SPromote.SummarySound.register_frame instruction effects found noWriteback source.machine register written,
        SPromote.SummarySound.register_frame instruction effects found noWriteback other.machine register written]
      exact related.registers register carried
  · by_cases written : 32 ∈ effects.definitions
    · exact SPromote.PureSound.flags_congr instruction effects found eligible source.machine other.machine inputs related.stack written
    · rw [SPromote.ScalarFrame.flags_frame instruction effects found eligible source.machine written,
        SPromote.ScalarFrame.flags_frame instruction effects found eligible other.machine written]
      exact related.flags

theorem twin_pure_step (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (instruction : Arm64.Instr) (actual : Position.source index = instruction)
    (effects : SPromote.Static.Effects) (found : SPromote.Static.effects instruction = some effects)
    (eligible : SPromote.PureSound.supported instruction = true)
    (ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996))
    (edge : next ∈ twinSuccessors index instruction) (notPool : next ≠ 4995 ∧ next ≠ 4996)
    (sourceSafe : ∀ event ∈ Lower.accesses instruction source.machine, FragmentV1Machine.AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses instruction other.machine, FragmentV1Machine.AccessAllowed other event) :
    TwinRelated run next (Word.exec instruction source) (Word.exec instruction other) := by
  have forms := pure_origin_form instruction eligible (actual ▸ source_origin_form index bound)
  have left := ReservedRows.source index bound source.machine
  have right := ReservedRows.source index bound other.machine
  rw [actual] at left right
  have data := twin_pure_results run index next source other related bound instruction actual effects found eligible ordinary edge
  have noLeft := SafetyShape.no_stores instruction forms.2.2 source.machine
  have noRight := SafetyShape.no_stores instruction forms.2.2 other.machine
  refine ⟨related.sourceEntry,related.otherEntry,left.2.1.trans related.sourceBase,right.2.1.trans related.otherBase,
    data.1,data.2,left.1.trans (related.stack.trans right.1.symm),?_,
    twin_links_no_stores run source other instruction related.links noLeft noRight,
    twin_memory_no_stores run source other instruction related.memory noLeft noRight,
    twin_pool_step run index source other instruction related sourceSafe otherSafe,?_,?_⟩
  · dsimp only [Word.exec]
    rw [RegisterPath.one instruction 30 source.machine forms.2.1,RegisterPath.one instruction 30 other.machine forms.2.1]
    exact related.link
  · intro equal
    exact False.elim (notPool.1 equal)
  · intro equal
    exact False.elim (notPool.2 equal)

end SClean.Split.Safety
