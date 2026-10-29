import SShape.Split.Safety.Chunks
import SShape.Split.Safety.Ordinary

/-!
[inferred] Induct on the actual remaining source trace. A fusion consumes a
proved literal prefix; an ordinary step consumes one actual source word.
Only the local chunk callback remains for the five explicitly listed entries.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lift independent local access proofs to the exact frozen projection.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

def TraceStatement (run : Run) (instructions : List Instr) (source target : FragmentV1Machine.State) : Prop :=
  ∀ i, i < 4419 → Local.boundary i = true → Related run i source target →
    Word.Located STune.tunedImage instructions source → Word.Safe instructions source →
    Monitor.Path run.a instructions source →
    (Word.execute instructions source).machine.pc = run.target.entry.machine.x 30 →
    Word.Safe (project instructions source) target

theorem trace (run : Run)
    (chunks : ∀ i, i = 76 ∨ i = 3362 ∨ i = 3390 ∨ i = 1844 ∨ i = 3934 → ChunkSound i)
    (instructions : List Instr) (source target : FragmentV1Machine.State) : TraceStatement run instructions source target := by
  have all : ∀ n, ∀ instructions : List Instr, ∀ source target : FragmentV1Machine.State,
      instructions.length = n → TraceStatement run instructions source target := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro instructions source target length i bound boundary related located safe monitor returned
      cases instructions with
      | nil => trivial
      | cons instruction rest =>
        cases entry : Local.entry i with
        | true =>
          obtain ⟨last,oldCode,newCode,tail,lastBound,lastBoundary,nonempty,equal,emitted,newSafe,after⟩ :=
            chunks i (entry_cases i entry) run source target (instruction::rest) related located safe monitor returned
          have small : tail.length < n := by
            have positive : 0 < oldCode.length := by cases oldCode <;> simp_all
            have sizes := congrArg List.length equal
            simp only [List.length_cons,List.length_append] at sizes
            simp only [List.length_cons] at length
            omega
          have sourceLocated : Word.Located STune.tunedImage tail (Word.execute oldCode source) := by
            rw [equal,Word.located_append] at located
            exact located.2
          have sourceSafe : Word.Safe tail (Word.execute oldCode source) := by
            rw [equal,Word.safe_append] at safe
            exact safe.2
          have sourceMonitor : Monitor.Path run.a tail (Word.execute oldCode source) := by
            rw [equal,Monitor.path_append] at monitor
            exact monitor.2
          have sourceReturned : (Word.execute tail (Word.execute oldCode source)).machine.pc = run.target.entry.machine.x 30 := by
            rw [←Word.execute_append,←equal]
            exact returned
          have later := ih tail.length small tail (Word.execute oldCode source) (Word.execute newCode target)
            rfl last lastBound lastBoundary after sourceLocated sourceSafe sourceMonitor sourceReturned
          rw [equal,project_append,emitted,Word.safe_append]
          exact ⟨newSafe,later⟩
        | false =>
          have normal := boundary_normal i boundary entry
          have actual := source_current run source target related.heap i bound related.sourcePC instruction located.1
          subst instruction
          have step := ordinary run i source target bound normal related monitor.1 safe.1
          rw [normal_project run i source target bound normal related rest]
          constructor
          · rw [(normal_recipe i bound normal).2.1]
            exact step.safe
          · rw [(normal_recipe i bound normal).2.1]
            cases rest with
            | nil => trivial
            | cons next tail =>
              obtain ⟨j,within,_actual,pc⟩ := located.2.1
              have jBound : j < 4419 := by rw [STune.DecodeFacts.instruction_count] at within; exact within
              have base : (Word.exec (Certificate.source i) source).entry.input.imageBase = run.a.imageBase := by
                rw [step.heap.sourceEntry]
                rfl
              rw [base] at pc
              have after := step.next j jBound pc
              have nextBoundary := Local.boundary_edge i j bound after.1 boundary entry
              have small : (next::tail).length < n := by simp only [List.length_cons] at length ⊢; omega
              exact ih (next::tail).length small (next::tail) (Word.exec (Certificate.source i) source)
                (Word.exec (Checker.relocated i) target) rfl j jBound nextBoundary after.2 located.2 safe.2 monitor.2 returned
  exact all instructions.length instructions source target rfl

#print axioms trace
end SShape.Split.Safety
