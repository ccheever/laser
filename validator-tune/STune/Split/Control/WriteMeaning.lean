import STune.Split.Control.Meaning
import STune.Split.Control.ScalarOps

/-!
[inferred] Fresh ADR names denote actual source execution; retained pool
addresses share the fixed image base rather than a relocated code pointer.
-- @ref LLP 0002.003#34-producers — interpret address-producing rows in actual states.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem linear_entry (block : Block) (offset : Nat) (start : FragmentV1Machine.State) :
    (linearPrefix block offset start).entry = start.entry := by
  unfold linearPrefix
  generalize (List.range (block.stop-block.start)).take offset = rows
  induction rows generalizing start with
  | nil => rfl
  | cons row rest ih => exact ih (Word.exec (source (block.start+row)) start)

theorem Meaning.adr_value {cursor source target} (meaning : Meaning cursor source target)
    (rd : Reg) (off : Addr) (actual : Certificate.source cursor.index = .adr false rd off) :
    (atom 4 cursor.index 0).eval meaning.environment = source.machine.pc+off := by
  change freshValue cursor.block meaning.left ⟨4,cursor.index,0⟩ = _
  unfold freshValue
  rw [actual]
  have offset : cursor.index-cursor.block.start = cursor.offset := by
    change cursor.block.start+cursor.offset-cursor.block.start = cursor.offset
    omega
  simp only [show (4 : Nat) ≠ 2 by decide,↓reduceIte,offset,←meaning.prefixRun]

theorem write_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (rd : Reg) (term : Term) (value : Addr) (bound : rd.toNat < 31)
    (holds : DataHolds values environment state) (actual : term.eval environment = value) :
    DataHolds (update values rd.toNat term) environment (state.writeX rd value) := by
  intro q valid
  rw [view_write_data state rd value q valid]
  unfold update
  by_cases same : q = rd.toNat
  · simp only [same,bound,and_self,↓reduceIte]
    exact actual
  · simp only [same,false_and,↓reduceIte]
    exact holds q valid

theorem adr_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (rd : Reg) (term : Term) (off : Addr) (bound : rd.toNat < 31)
    (holds : DataHolds values environment state) (actual : term.eval environment = state.pc+off) :
    DataHolds (update values rd.toNat term) environment (Arm64.exec (.adr false rd off) state) :=
  write_data values environment state rd term (state.pc+off) bound holds actual

theorem adr_link (state : Arm64.State) (rd : Reg) (off : Addr) (bound : rd.toNat < 30) :
    (Arm64.exec (.adr false rd off) state).x 30 = state.x 30 :=
  SPromote.SummarySound.register_write_frame state rd (state.pc+off) false 30 (by omega)

end STune.Split.Control
