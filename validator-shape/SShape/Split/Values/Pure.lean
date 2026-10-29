import SShape.Split.Values.Prefix
import SShape.Split.Values.MacroPaths
import SShape.Split.Values.Fields

-- @ref LLP 0002.003#34-producers — lift literal CFG plans to actual source locations, projection, and memory framing.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ValidPlan (plan : Plan) : Prop := ∀ index instruction, (index,instruction) ∈ plan →
  index < 4419 ∧ Certificate.source index = instruction

theorem plan_located (plan : Plan) (base : Addr) (stop : Nat) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base) (valid : ValidPlan plan) (pcs : PCs base stop plan source.machine) :
    Word.Located STune.tunedImage (instructions plan) source ∧
      (Word.execute (instructions plan) source).machine.pc = base+BitVec.ofNat 64 (4*stop) := by
  induction plan generalizing source with
  | nil => exact ⟨trivial,pcs⟩
  | cons item rest ih =>
    rcases item with ⟨index,instruction⟩
    have first := valid index instruction (by simp)
    have actual := source_found index first.1
    rw [first.2] at actual
    have tail := ih (Word.exec instruction source) entry
      (fun i candidate member => valid i candidate (List.mem_cons_of_mem _ member)) pcs.2
    refine ⟨⟨⟨index,?_,actual,?_⟩,tail.1⟩,tail.2⟩
    · rw [STune.DecodeFacts.instruction_count]
      exact first.1
    · rw [entry]
      exact pcs.1

theorem plan_project (plan : Plan) (base : Addr) (stop : Nat) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base) (valid : ValidPlan plan) (pcs : PCs base stop plan source.machine) :
    project (instructions plan) source = plan.flatMap (fun item => Certificate.emitted item.1) := by
  induction plan generalizing source with
  | nil => rfl
  | cons item rest ih =>
    rcases item with ⟨index,instruction⟩
    have first := valid index instruction (by simp)
    have coordinate := sourceIndex_of_pc source index first.1 (by rw [entry]; exact pcs.1)
    change Certificate.emitted (sourceIndex source) ++ project (instructions rest) (Word.exec instruction source) = _
    rw [coordinate,ih (Word.exec instruction source) entry
      (fun i candidate member => valid i candidate (List.mem_cons_of_mem _ member)) pcs.2]
    rfl

theorem eligible_no_stores (instruction : Instr) (eligible : PureCases.eligible instruction = true)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> first | rfl | contradiction

theorem pure_frame (code : List Instr) (source : FragmentV1Machine.State)
    (eligible : code.all PureCases.eligible = true) :
    ∀ address, (Word.execute code source).machine.mem address = source.machine.mem address ∧
      (Word.execute code source).initialized address = source.initialized address := by
  induction code generalizing source with
  | nil => exact fun _ => ⟨rfl,rfl⟩
  | cons instruction rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at eligible
    have first := no_store_frame instruction source (eligible_no_stores instruction eligible.1 source.machine)
    have tail := ih (Word.exec instruction source) eligible.2
    exact fun address => ⟨(tail address).1.trans (first address).1,(tail address).2.trans (first address).2⟩

end SShape.Split.Values
