import SDscan.Split.Line.Prior.Monitored
import SDscan.Split.Line.Prior.Homes

/-! [inferred] The preceding native scans do not write any byte or ghost.
Their actual returning source trace must leave through the registered joins;
all internal PCs and edges are checked against real decoded source words.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — carry canonical homes through a real preceding scan without assuming a dscan row.
-/
namespace SDscan.Split.Line.Prior.Block
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def inside (kind i : Nat) : Prop := match kind with
  | 0 => 1832 ≤ i ∧ i ≤ 1874
  | 1 => 3361 ≤ i ∧ i ≤ 3402
  | 2 => i = 3669 ∨ (4392 ≤ i ∧ i ≤ 4422)
  | _ => False
instance (kind i : Nat) : Decidable (inside kind i) := by unfold inside; split <;> infer_instance
def joins (kind : Nat) : List Nat := match kind with | 0 => [1889] | 1 => [3446] | 2 => [3677,3719] | _ => []
def noReturn : Instr → Bool | .branchReg .. => false | _ => true
def check (kind i : Nat) : Bool := if inside kind i then match codeAt i with
  | none => false
  | some instruction => Baseline.noStore instruction && noReturn instruction &&
      (successors demandData.calls i instruction).all fun j => decide (inside kind j ∨ j ∈ joins kind)
  else true
theorem checked : ∀ kind : Fin 3, (List.range 4423).all (check kind.val) = true := by decide +kernel

theorem facts (kind : Fin 3) (i : Nat) (bound : i < 4423) (active : inside kind.val i)
    (instruction : Instr) (actual : codeAt i = some instruction) :
    Baseline.noStore instruction = true ∧ noReturn instruction = true ∧
      ∀ j ∈ successors demandData.calls i instruction, inside kind.val j ∨ j ∈ joins kind.val := by
  have cert := List.all_eq_true.mp (checked kind) i (List.mem_range.mpr bound)
  simp only [check,active,↓reduceIte,actual,Bool.and_eq_true,List.all_eq_true,decide_eq_true_eq] at cert
  exact ⟨cert.1.1,cert.1.2,cert.2⟩

theorem returns_at (run : Run 3) (instruction : Instr) (state : Arm64.State) (checked : noReturn instruction = true) :
    ReturnsAt run instruction state := by
  intro rn returned same
  rw [same] at checked
  contradiction

theorem no_stores (i : Nat) (bound : i < 4423) (instruction : Instr) (actual : codeAt i = some instruction)
    (checked : Baseline.noStore instruction = true) (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  have form := context_form instruction (source_context i bound instruction actual).2
  have shape := context_data_shape instruction form
  cases shape with
  | free _ proof => exact (data_free_effects instruction proof state).2
  | memory load size rt rn mode plain => cases load with
    | true => rfl
    | false => contradiction

theorem joins_bound (kind : Fin 3) (j : Nat) (member : j ∈ joins kind.val) : j < 4423 ∧ ¬inside kind.val j := by
  have finite : ∀ k : Fin 3, (joins k.val).all (fun j => decide (j < 4423 ∧ ¬inside k.val j)) = true := by decide +kernel
  exact of_decide_eq_true (List.all_eq_true.mp (finite kind) j member)

theorem final_impossible (kind : Fin 3) : ¬inside kind.val 4423 ∧ 4423 ∉ joins kind.val := by
  have finite : ∀ k : Fin 3, ¬inside k.val 4423 ∧ 4423 ∉ joins k.val := by decide +kernel
  exact finite kind

def Exit (run : Run 3) (remaining : List Instr) (source : FragmentV1Machine.State) (kind : Fin 3) : Prop :=
  ∃ code instruction rest final,
    remaining = code++instruction::rest ∧ code ≠ [] ∧ final = Word.execute code source ∧
    sourceIndex run final ∈ joins kind.val ∧
    final.machine.mem = source.machine.mem ∧ final.initialized = source.initialized

theorem exit (run : Run 3) (trace : SourceTrace run) (kind : Fin 3)
    (remaining : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace remaining source) (nonempty : remaining ≠ [])
    (active : inside kind.val (sourceIndex run source)) : Exit run remaining source kind := by
  induction remaining generalizing source with
  | nil => contradiction
  | cons instruction rest ih =>
    have position := history.position
    have cert := facts kind _ position.1 active instruction position.2.1
    have stores := no_stores _ position.1 instruction position.2.1 cert.1 source.machine
    have memory : (Word.exec instruction source).machine.mem = source.machine.mem := no_stores_memory instruction source.machine stores
    have ghosts := no_stores_ghosts instruction source stores
    cases rest with
    | nil =>
      have edge := actual_final history
      have impossible := cert.2.2 4423 edge
      exact False.elim (impossible.elim (final_impossible kind).1 (final_impossible kind).2)
    | cons following later =>
      have edge := actual_next history (returns_at run instruction source.machine cert.2.1)
      rcases cert.2.2 _ edge with activeNext | joined
      · obtain ⟨code,last,tail,final,split,positive,finalEq,atJoin,mem,init⟩ :=
          ih (Word.exec instruction source) history.next (by simp) activeNext
        refine ⟨instruction::code,last,tail,final,?_,by simp,finalEq,atJoin,mem.trans memory,init.trans ghosts⟩
        simpa only [List.cons_append] using congrArg (List.cons instruction) split
      · exact ⟨[instruction],following,later,Word.exec instruction source,rfl,by simp,rfl,joined,memory,ghosts⟩

theorem homes (old : SShape.Run) (source final : FragmentV1Machine.State)
    (before : ScalarTyping.Typing.Homes (ScalarTyping.Typing.environment old) source)
    (memory : final.machine.mem = source.machine.mem) (ghosts : final.initialized = source.initialized) :
    ScalarTyping.Typing.Homes (ScalarTyping.Typing.environment old) final := by
  intro cell member initialized
  rw [ghosts] at initialized
  have known := before cell member initialized
  change ScalarTyping.Typing.Tag (ScalarTyping.Typing.environment old) cell.2 (final.machine.mem.readLE _ 8)
  rw [memory]
  exact known

#print axioms exit
#print axioms homes
end SDscan.Split.Line.Prior.Block
