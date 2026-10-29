import SShape.Split.Values.SourceCode
import SShape.Split.Values.Pure

-- @ref LLP 0002.003#34-producers — quote the fixed 15-to-8-word guarded scan recipe.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := oneTargetInstruction) "one_target_instruction%" num : term
open Meta Elab Term in
@[term_elab oneTargetInstruction] unsafe def elabOneTargetInstruction : TermElab := fun stx _ => do
  let index := (⟨stx[1]⟩ : TSyntax `num).getNat
  let value ← evalExpr Instr (mkConst ``Instr) (mkApp (mkConst ``Certificate.target) (mkNatLit index))
  return toExpr value

def s76 : Instr := one_source_instruction% 76
theorem s76_eq : s76 = Certificate.source 76 := by decide +kernel

def s77 : Instr := one_source_instruction% 77
theorem s77_eq : s77 = Certificate.source 77 := by decide +kernel

def s78 : Instr := one_source_instruction% 78
theorem s78_eq : s78 = Certificate.source 78 := by decide +kernel

def s79 : Instr := one_source_instruction% 79
theorem s79_eq : s79 = Certificate.source 79 := by decide +kernel

def s80 : Instr := one_source_instruction% 80
theorem s80_eq : s80 = Certificate.source 80 := by decide +kernel

def s81 : Instr := one_source_instruction% 81
theorem s81_eq : s81 = Certificate.source 81 := by decide +kernel

def s82 : Instr := one_source_instruction% 82
theorem s82_eq : s82 = Certificate.source 82 := by decide +kernel

def s83 : Instr := one_source_instruction% 83
theorem s83_eq : s83 = Certificate.source 83 := by decide +kernel

def s84 : Instr := one_source_instruction% 84
theorem s84_eq : s84 = Certificate.source 84 := by decide +kernel

def s85 : Instr := one_source_instruction% 85
theorem s85_eq : s85 = Certificate.source 85 := by decide +kernel

def s86 : Instr := one_source_instruction% 86
theorem s86_eq : s86 = Certificate.source 86 := by decide +kernel

def s87 : Instr := one_source_instruction% 87
theorem s87_eq : s87 = Certificate.source 87 := by decide +kernel

def s88 : Instr := one_source_instruction% 88
theorem s88_eq : s88 = Certificate.source 88 := by decide +kernel

def s89 : Instr := one_source_instruction% 89
theorem s89_eq : s89 = Certificate.source 89 := by decide +kernel

def s90 : Instr := one_source_instruction% 90
theorem s90_eq : s90 = Certificate.source 90 := by decide +kernel

def t76 : Instr := one_target_instruction% 76
theorem t76_eq : t76 = Certificate.target 76 := by decide +kernel

def t77 : Instr := one_target_instruction% 77
theorem t77_eq : t77 = Certificate.target 77 := by decide +kernel

def t78 : Instr := one_target_instruction% 78
theorem t78_eq : t78 = Certificate.target 78 := by decide +kernel

def t79 : Instr := one_target_instruction% 79
theorem t79_eq : t79 = Certificate.target 79 := by decide +kernel

def t80 : Instr := one_target_instruction% 80
theorem t80_eq : t80 = Certificate.target 80 := by decide +kernel

def t81 : Instr := one_target_instruction% 81
theorem t81_eq : t81 = Certificate.target 81 := by decide +kernel

def t82 : Instr := one_target_instruction% 82
theorem t82_eq : t82 = Certificate.target 82 := by decide +kernel

def t83 : Instr := one_target_instruction% 83
theorem t83_eq : t83 = Certificate.target 83 := by decide +kernel

def entryPlan : Plan := [(76, s76), (77, s77), (78, s78), (79, s79)]
def stopPlan : Plan := [(76, s76), (77, s77), (78, s78), (79, s79), (80, s80), (81, s81), (82, s82), (83, s83), (84, s84), (85, s85), (86, s86), (87, s87)]
def morePlan : Plan := [(76, s76), (77, s77), (78, s78), (79, s79), (80, s80), (81, s81), (82, s82), (83, s83), (84, s84), (85, s85), (86, s86), (87, s87), (88, s88), (89, s89), (90, s90)]
def entryTarget : List Instr := [t76,t77]
def stopTarget : List Instr := [t76,t77,t78,t79,t80,t81]
def moreTarget : List Instr := [t76,t77,t78,t79,t80,t81,t82,t83]

def descriptor (state : Arm64.State) : Addr := state.mem.readLE (state.x 6+19616) 8
def byte (state : Arm64.State) : Addr := (state.mem.readLE (descriptor state+state.x 13) 1).setWidth 64

def readOnly : Instr → Bool
  | .memory false .. | .pair false .. => false
  | _ => true

theorem readOnly_no_stores (instruction : Instr) (state : Arm64.State) (checked : readOnly instruction = true) :
    Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> try rfl <;> try contradiction
  all_goals cases ‹Bool› <;> first | contradiction | rfl

theorem readOnly_memory (instruction : Instr) (state : Arm64.State) (checked : readOnly instruction = true) :
    (Arm64.exec instruction state).mem = state.mem := by
  funext address
  apply Arm64.Conformance.exec_frame
  intro location bytes member
  rw [readOnly_no_stores instruction state checked] at member
  contradiction

theorem readOnly_frame (code : List Instr) (source : FragmentV1Machine.State) (checked : code.all readOnly = true) :
    ∀ address, (Word.execute code source).machine.mem address = source.machine.mem address ∧
      (Word.execute code source).initialized address = source.initialized address := by
  induction code generalizing source with
  | nil => exact fun _ => ⟨rfl,rfl⟩
  | cons instruction rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    have first := no_store_frame instruction source (readOnly_no_stores instruction source.machine checked.1)
    have tail := ih (Word.exec instruction source) checked.2
    exact fun address => ⟨(tail address).1.trans (first address).1,(tail address).2.trans (first address).2⟩

end SShape.Split.Values.Scan
